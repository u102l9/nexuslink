// SPDX-License-Identifier: MPL-2.0
//! Per-device link policy: the runtime state behind `nexuslink_protocol::link`.
//!
//! The user's [`LinkMode`] and the last good path are persisted with the peer
//! (schema v19); the timers in [`LinkRuntime`] are process-local. The pure
//! decision is `nexuslink_protocol::link::decide_link`, fed here from the
//! node's existing observations (`dial_failures`, mDNS sightings, sessions).

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use nexuslink_protocol::{
    DeviceId,
    link::{LinkDecision, LinkMode, LinkPolicyView, PathClass, decide_link},
};

use crate::store::Store;

/// Observations for one peer that only matter while this process runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkRuntime {
    pub mode: LinkMode,
    pub active: Option<PathClass>,
    pub last_good_path: Option<PathClass>,
    relay_since: Option<Instant>,
    last_switch: Option<Instant>,
    last_probe: Option<Instant>,
    probe_ok: Option<bool>,
    /// Bytes sent over each class since the last time the UI asked. Only for
    /// the Connection Doctor; not persisted with the peer.
    pub lan_bytes: u64,
    pub relay_bytes: u64,
}

impl LinkRuntime {
    pub fn new(mode: LinkMode) -> Self {
        LinkRuntime {
            mode,
            active: None,
            last_good_path: None,
            relay_since: None,
            last_switch: None,
            last_probe: None,
            probe_ok: None,
            lan_bytes: 0,
            relay_bytes: 0,
        }
    }

    fn ages(&self, now: Instant) -> (Option<Duration>, Option<Duration>, Option<Duration>) {
        (
            self.relay_since.map(|t| now.saturating_duration_since(t)),
            self.last_switch.map(|t| now.saturating_duration_since(t)),
            self.last_probe.map(|t| now.saturating_duration_since(t)),
        )
    }

    /// The pure view the decision reads. `lan_failures`, `lan_sighting_age` and
    /// `remote_files_allowed` come from the node, which already owns them.
    pub fn view(
        &self,
        now: Instant,
        lan_failures: u32,
        lan_sighting_age: Option<Duration>,
        remote_files_allowed: bool,
    ) -> LinkPolicyView {
        let (relay_dwell, since_switch, since_probe) = self.ages(now);
        LinkPolicyView {
            mode: self.mode,
            active: self.active,
            lan_failures,
            lan_sighting_age,
            relay_dwell,
            since_switch,
            since_probe,
            lan_probe_ok: self.probe_ok,
            remote_files_allowed,
        }
    }

    pub fn decide(
        &self,
        now: Instant,
        lan_failures: u32,
        lan_sighting_age: Option<Duration>,
        remote_files_allowed: bool,
    ) -> LinkDecision {
        decide_link(&self.view(now, lan_failures, lan_sighting_age, remote_files_allowed))
    }

    /// Records what a path change (or a probe) did. Returns whether anything
    /// about the active path changed, so the caller can wake the supervisor.
    pub fn apply(&mut self, decision: LinkDecision, now: Instant) -> bool {
        match decision {
            LinkDecision::ProbeLan => {
                self.last_probe = Some(now);
                self.probe_ok = None;
                false
            }
            LinkDecision::ReturnToLan { .. } => {
                self.switch_to(Some(PathClass::Lan), now);
                true
            }
            LinkDecision::DialRelay => {
                if self.active == Some(PathClass::Relay) {
                    false
                } else {
                    self.switch_to(Some(PathClass::Relay), now);
                    true
                }
            }
            LinkDecision::DialLan | LinkDecision::Idle => {
                self.active = None;
                false
            }
            LinkDecision::Stay => false,
        }
    }

    /// A session came up (or went away) on `path`.
    pub fn on_session(&mut self, path: Option<PathClass>, now: Instant) {
        if path != self.active {
            self.switch_to(path, now);
            return;
        }
        if path.is_some_and(PathClass::is_relay) && self.relay_since.is_none() {
            self.relay_since = Some(now);
        }
    }

    fn switch_to(&mut self, path: Option<PathClass>, now: Instant) {
        if let Some(class) = path {
            self.last_good_path = Some(class);
        }
        self.active = path;
        self.relay_since = path.is_some_and(PathClass::is_relay).then_some(now);
        self.last_switch = Some(now);
        self.probe_ok = None;
    }

    /// A LAN probe answered (or didn't). A failure is held until a fresh mDNS
    /// sighting makes another probe due (`decide_link`).
    pub fn on_probe(&mut self, ok: bool) {
        self.probe_ok = Some(ok);
    }

    /// A direct dial failed; the node already owns the count, this only clears
    /// a stale probe result so a new sighting can trigger a probe.
    pub fn on_dial_failed(&mut self) {
        self.probe_ok = None;
    }

    /// A user changed the mode: forget switch timers so the new choice takes
    /// effect at once, but keep the byte counters and `last_good_path`.
    pub fn set_mode(&mut self, mode: LinkMode) {
        self.mode = mode;
        self.last_switch = None;
        self.last_probe = None;
        self.probe_ok = None;
    }

    pub fn record_bytes(&mut self, path: PathClass, bytes: u64) {
        match path {
            PathClass::Relay => self.relay_bytes = self.relay_bytes.saturating_add(bytes),
            PathClass::Lan | PathClass::Usb => self.lan_bytes = self.lan_bytes.saturating_add(bytes),
        }
    }
}

/// The link policy of every paired device. The store stays on `Shared`: it
/// owns the one SQLite connection, and this holds only process-local timers.
#[derive(Debug, Default)]
pub struct LinkPolicy {
    runtimes: Mutex<HashMap<DeviceId, LinkRuntime>>,
}

impl LinkPolicy {
    /// Loads the per-device choices. A peer paired before v19 reads as `auto`,
    /// which is what `ALTER TABLE ... DEFAULT 'auto'` wrote for it.
    pub fn load(store: &Store) -> Self {
        let runtimes = store
            .all_link_modes()
            .unwrap_or_default()
            .into_iter()
            .map(|(id, mode)| {
                let mut runtime = LinkRuntime::new(mode);
                runtime.last_good_path = store.last_good_path(&id).ok().flatten();
                (id, runtime)
            })
            .collect();
        LinkPolicy { runtimes: Mutex::new(runtimes) }
    }

    pub fn mode(&self, peer: &DeviceId) -> LinkMode {
        self.with(peer, |r| r.mode)
    }

    /// Whether any paired device's mode may want the relay. The default is
    /// `auto`, so this is true for a normal installation: the relay has to be
    /// ready before the LAN disappears, not after.
    pub fn any_relay_capable(&self) -> bool {
        self.runtimes.lock().expect("link policy lock").values().any(|r| r.mode.allows_relay())
    }

    /// Whether a peer is actually on (or trying) the relay now.
    pub fn any_relay_active(&self) -> bool {
        self.runtimes
            .lock()
            .expect("link policy lock")
            .values()
            .any(|r| r.active.is_some_and(PathClass::is_relay) || r.mode == LinkMode::RelayOnly)
    }

    /// A device explicitly set to the relay needs it from startup.
    pub fn any_relay_only(&self) -> bool {
        self.runtimes.lock().expect("link policy lock").values().any(|r| r.mode == LinkMode::RelayOnly)
    }

    /// Called when a device is paired, or when its row was read for the first
    /// time after an upgrade from a schema without the column.
    pub fn ensure(&self, peer: &DeviceId) {
        let mut runtimes = self.runtimes.lock().expect("link policy lock");
        runtimes.entry(*peer).or_insert_with(|| LinkRuntime::new(LinkMode::Auto));
    }

    /// Persists and applies a new mode. Returns whether it changed; the caller
    /// wakes the peer's supervisor so the path is reconsidered at once.
    pub fn set_mode(&self, peer: &DeviceId, mode: LinkMode) -> bool {
        let mut runtimes = self.runtimes.lock().expect("link policy lock");
        let runtime = runtimes.entry(*peer).or_insert_with(|| LinkRuntime::new(mode));
        if runtime.mode == mode {
            return false;
        }
        runtime.set_mode(mode);
        true
    }

    pub fn runtime(&self, peer: &DeviceId) -> LinkRuntime {
        let mut runtimes = self.runtimes.lock().expect("link policy lock");
        runtimes.entry(*peer).or_insert_with(|| LinkRuntime::new(LinkMode::Auto)).clone()
    }

    pub fn with<R>(&self, peer: &DeviceId, f: impl FnOnce(&LinkRuntime) -> R) -> R {
        self.ensure(peer);
        let runtimes = self.runtimes.lock().expect("link policy lock");
        f(runtimes.get(peer).expect("ensure inserted"))
    }

    pub fn update(&self, peer: &DeviceId, f: impl FnOnce(&mut LinkRuntime)) {
        self.ensure(peer);
        let mut runtimes = self.runtimes.lock().expect("link policy lock");
        if let Some(runtime) = runtimes.get_mut(peer) {
            f(runtime);
        }
    }

    /// What the Connection Doctor shows for one device.
    pub fn report(&self, peer: &DeviceId, store: &Store) -> LinkReport {
        let r = self.runtime(peer);
        LinkReport {
            mode: r.mode,
            active: r.active,
            last_good_path: r.last_good_path,
            lan_bytes: r.lan_bytes,
            relay_bytes: r.relay_bytes,
            store_lan_bytes: store.link_bytes(peer, false).unwrap_or(0),
            store_relay_bytes: store.link_bytes(peer, true).unwrap_or(0),
        }
    }

    /// Adds to the persisted per-path counters and to the runtime ones.
    pub fn record_bytes(&self, peer: &DeviceId, store: &Store, path: PathClass, bytes: u64) {
        let _ = store.add_link_bytes(peer, path.is_relay(), bytes);
        self.update(peer, |r| r.record_bytes(path, bytes));
    }
}

/// The per-device state the UI reads (`doctor.rs`, `bridge/diagnostics.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkReport {
    pub mode: LinkMode,
    pub active: Option<PathClass>,
    pub last_good_path: Option<PathClass>,
    pub lan_bytes: u64,
    pub relay_bytes: u64,
    pub store_lan_bytes: u64,
    pub store_relay_bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(sec: u64) -> Instant {
        Instant::now() + Duration::from_secs(sec)
    }

    #[test]
    fn a_new_runtime_starts_on_the_lan() {
        let r = LinkRuntime::new(LinkMode::Auto);
        assert_eq!(r.decide(at(0), 0, None, false), LinkDecision::DialLan);
        assert_eq!(r.active, None);
    }

    #[test]
    fn applying_a_fallback_starts_the_dwell_timer() {
        let mut r = LinkRuntime::new(LinkMode::Auto);
        assert!(r.apply(LinkDecision::DialRelay, at(10)));
        assert_eq!(r.active, Some(PathClass::Relay));
        assert_eq!(r.last_good_path, Some(PathClass::Relay));
        // Too soon to come back, even with a successful probe.
        r.on_probe(true);
        assert_eq!(r.decide(at(20), 0, Some(Duration::from_secs(1)), false), LinkDecision::Stay);
        assert_eq!(r.decide(at(200), 0, Some(Duration::from_secs(1)), false), LinkDecision::ReturnToLan { drain: true });
    }

    #[test]
    fn probes_are_recorded_and_cleared_by_a_new_sighting() {
        let mut r = LinkRuntime::new(LinkMode::LanPreferred);
        r.apply(LinkDecision::DialRelay, at(0));
        assert_eq!(r.decide(at(200), 0, Some(Duration::from_secs(1)), false), LinkDecision::ProbeLan);
        r.apply(LinkDecision::ProbeLan, at(200));
        assert_eq!(r.decide(at(201), 0, Some(Duration::from_secs(1)), false), LinkDecision::Stay);
        r.on_probe(false);
        assert_eq!(r.decide(at(260), 0, Some(Duration::from_secs(1)), false), LinkDecision::Stay);
        r.on_dial_failed();
        assert_eq!(r.decide(at(260), 0, Some(Duration::from_secs(1)), false), LinkDecision::ProbeLan);
    }

    #[test]
    fn mode_changes_reset_the_switch_timers() {
        let mut r = LinkRuntime::new(LinkMode::Auto);
        r.apply(LinkDecision::DialRelay, at(0));
        r.set_mode(LinkMode::LanOnly);
        assert_eq!(r.decide(at(1), 0, None, false), LinkDecision::ReturnToLan { drain: true });
        assert!(r.apply(LinkDecision::ReturnToLan { drain: true }, at(1)));
        assert_eq!(r.active, Some(PathClass::Lan));
    }

    #[test]
    fn byte_counters_split_local_from_relay() {
        let mut r = LinkRuntime::new(LinkMode::Auto);
        r.record_bytes(PathClass::Lan, 100);
        r.record_bytes(PathClass::Usb, 50);
        r.record_bytes(PathClass::Relay, 7);
        assert_eq!((r.lan_bytes, r.relay_bytes), (150, 7));
    }

    #[test]
    fn a_repeated_session_does_not_restart_the_dwell() {
        let mut r = LinkRuntime::new(LinkMode::Auto);
        r.on_session(Some(PathClass::Relay), at(0));
        r.on_session(Some(PathClass::Relay), at(50));
        assert_eq!(r.decide(at(70), 0, Some(Duration::from_secs(1)), false), LinkDecision::Stay);
        assert_eq!(r.decide(at(200), 0, Some(Duration::from_secs(1)), false), LinkDecision::ProbeLan);
    }
}
