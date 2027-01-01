// SPDX-License-Identifier: MPL-2.0
//! Per-device link mode and the pure rules for choosing LAN, USB or relay.
//!
//! Kept in the protocol crate (no I/O) so the core, the FFI bridge and both
//! apps agree on the same names and the same state machine. The runtime that
//! feeds [`LinkPolicyView`] and acts on [`LinkDecision`] is
//! `nexuslink_core::link_policy`; see `docs/technical/link-mode.md`.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// A user's choice for one paired device, stored with the peer (schema v19)
/// and announced in `hello.link_mode`. Changing it never needs the peer's
/// agreement: which path *this* device dials is a local decision.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkMode {
    /// LAN (or cable) first; fall back to the relay when it can't be reached,
    /// and come back when it can. The default, including for peers paired
    /// before this setting existed.
    #[default]
    Auto,
    /// Like [`LinkMode::Auto`], but probes for the LAN sooner and returns to it
    /// after a shorter stay on the relay.
    LanPreferred,
    /// Never use the relay. If the LAN is gone the device is simply offline.
    LanOnly,
    /// Always use the relay, even on the same network. For diagnosis.
    RelayOnly,
}

impl LinkMode {
    /// The on-disk and on-the-wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            LinkMode::Auto => "auto",
            LinkMode::LanPreferred => "lan_preferred",
            LinkMode::LanOnly => "lan_only",
            LinkMode::RelayOnly => "relay_only",
        }
    }

    /// An unknown or missing value is [`LinkMode::Auto`], so a database written
    /// by a newer build still opens here (like `power_from_str` in the store).
    pub fn from_storage(s: &str) -> Self {
        match s {
            "lan_preferred" => LinkMode::LanPreferred,
            "lan_only" => LinkMode::LanOnly,
            "relay_only" => LinkMode::RelayOnly,
            _ => LinkMode::Auto,
        }
    }

    pub fn allows_relay(self) -> bool {
        !matches!(self, LinkMode::LanOnly)
    }

    pub fn allows_lan(self) -> bool {
        !matches!(self, LinkMode::RelayOnly)
    }

    /// Whether a failed LAN dial may fall back to the relay.
    pub fn may_fall_back(self) -> bool {
        matches!(self, LinkMode::Auto | LinkMode::LanPreferred)
    }

    /// Whether a relay session may move back to a LAN one on its own.
    pub fn may_return_to_lan(self) -> bool {
        matches!(self, LinkMode::Auto | LinkMode::LanPreferred)
    }

    /// How long a relay session has to hold before it may be given up for a
    /// LAN one. Long enough that a phone crossing a Wi-Fi boundary for a
    /// moment doesn't make the link flap.
    pub fn min_relay_dwell(self) -> Duration {
        match self {
            LinkMode::LanPreferred => Duration::from_secs(15),
            _ => Duration::from_secs(60),
        }
    }

    /// Gap between the cheap LAN probes made while on the relay. The probe is
    /// one dial attempt with no payload, not a file or a state resync.
    pub fn lan_probe_interval(self) -> Duration {
        match self {
            LinkMode::LanPreferred => Duration::from_secs(10),
            _ => Duration::from_secs(30),
        }
    }
}

/// What the active connection to a device is carried over, coarser than
/// `ConnectionPath`: the relay is the only one that costs mobile data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathClass {
    Lan,
    /// USB ADB tunnel or USB tethering: local too, and cheaper than Wi-Fi.
    Usb,
    Relay,
}

impl PathClass {
    pub fn as_str(self) -> &'static str {
        match self {
            PathClass::Lan => "lan",
            PathClass::Usb => "usb",
            PathClass::Relay => "relay",
        }
    }

    pub fn from_storage(s: &str) -> Option<Self> {
        match s {
            "lan" => Some(PathClass::Lan),
            "usb" => Some(PathClass::Usb),
            "relay" => Some(PathClass::Relay),
            _ => None,
        }
    }

    pub fn is_local(self) -> bool {
        !matches!(self, PathClass::Relay)
    }

    pub fn is_relay(self) -> bool {
        matches!(self, PathClass::Relay)
    }
}

/// Consecutive LAN dials that had no answer before the relay is tried. One
/// timeout is often a phone dozing or a Wi-Fi handover; three is a device that
/// isn't on this network.
pub const LAN_FAILURE_THRESHOLD: u32 = 3;

/// Minimum time between two path changes for one peer. Reuses the cadence of
/// the reconnect loop's wake cooldown (`node/dial.rs`), so a wake cannot undo
/// a switch that just happened.
pub const SWITCH_COOLDOWN: Duration = Duration::from_secs(120);

/// How recent an mDNS sighting has to be for a LAN probe to be worth it.
pub const LAN_SIGHTING_MAX_AGE: Duration = Duration::from_secs(90);

/// What the reconnect loop knows about one peer, read once at the top of a
/// pass. Ages rather than instants: this stays a pure function of its inputs,
/// like `node::dial::dial_step`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkPolicyView {
    pub mode: LinkMode,
    pub active: Option<PathClass>,
    /// Consecutive LAN dials that didn't reach the peer directly.
    pub lan_failures: u32,
    /// Age of the newest mDNS sighting, if there has been one.
    pub lan_sighting_age: Option<Duration>,
    /// How long the current relay session has held.
    pub relay_dwell: Option<Duration>,
    /// Time since the last path change (any direction).
    pub since_switch: Option<Duration>,
    /// Time since the last LAN probe, if one was made.
    pub since_probe: Option<Duration>,
    /// Result of the most recent LAN probe, when it has finished.
    pub lan_probe_ok: Option<bool>,
    /// `remote_files` is allowed for this peer: without it, `storage` is
    /// blocked on the relay by the security model.
    pub remote_files_allowed: bool,
}

/// The next thing the reconnect loop does about the *path*, on top of its
/// usual dial/backoff steps. `Stay` means "keep whatever the dial loop already
/// decided".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkDecision {
    /// No change: carry on with the ordinary dial loop.
    Stay,
    /// Dial LAN addresses only (or hold the cable).
    DialLan,
    /// Dial through the relay.
    DialRelay,
    /// Try one payload-free LAN dial while staying on the relay.
    ProbeLan,
    /// Leave the relay for a LAN session. `drain`: let in-flight bulk streams
    /// finish or park them before dropping this session.
    ReturnToLan { drain: bool },
    /// Stop dialing until something changes: no path the mode allows.
    Idle,
}

/// Chooses the path action for one peer. Pure: the caller owns the timers,
/// counters and the session itself.
pub fn decide_link(view: &LinkPolicyView) -> LinkDecision {
    // An explicit mode wins over every observation. Note that LanOnly on a
    // relay session must leave it: keeping it would spend the very traffic the
    // user forbade.
    if view.mode == LinkMode::LanOnly {
        return match view.active {
            Some(PathClass::Relay) => LinkDecision::ReturnToLan { drain: true },
            Some(_) => LinkDecision::Stay,
            None => LinkDecision::DialLan,
        };
    }
    if view.mode == LinkMode::RelayOnly {
        return match view.active {
            Some(PathClass::Relay) => LinkDecision::Stay,
            _ => LinkDecision::DialRelay,
        };
    }

    if view.active.is_some_and(PathClass::is_relay) {
        return on_relay(view);
    }
    if view.active.is_some_and(PathClass::is_local) {
        return LinkDecision::Stay;
    }

    // No session. Stay on the direct path until enough dials have failed,
    // then use the relay instead of doubling the backoff forever.
    if view.lan_failures >= LAN_FAILURE_THRESHOLD && view.mode.may_fall_back() {
        LinkDecision::DialRelay
    } else {
        LinkDecision::DialLan
    }
}

fn on_relay(view: &LinkPolicyView) -> LinkDecision {
    let dwell = view.relay_dwell.unwrap_or(Duration::ZERO);
    if dwell < view.mode.min_relay_dwell() || !view.mode.may_return_to_lan() {
        return LinkDecision::Stay;
    }
    // A switch that just happened gets its cooldown, even if the LAN came
    // back at once: otherwise a flapping Wi-Fi makes the two ends resync
    // their whole state over and over.
    if view.since_switch.is_some_and(|age| age < SWITCH_COOLDOWN) {
        return LinkDecision::Stay;
    }
    if view.lan_probe_ok == Some(true) {
        return LinkDecision::ReturnToLan { drain: true };
    }
    let fresh = view.lan_sighting_age.is_some_and(|age| age <= LAN_SIGHTING_MAX_AGE);
    let due = view.since_probe.is_none_or(|age| age >= view.mode.lan_probe_interval());
    if fresh && due && view.lan_probe_ok != Some(false) {
        return LinkDecision::ProbeLan;
    }
    LinkDecision::Stay
}

/// Whether a bulk stream (`files`, `photos`, `storage`, `backup`, `mirror`)
/// may run on `active`. On the relay, big transfers are parked and resumed
/// from their `.part` offset once the LAN is back; the send queue keeps them.
/// A user who forced [`LinkMode::RelayOnly`] has asked for exactly this path,
/// so the park doesn't apply to them.
pub fn bulk_allowed(mode: LinkMode, active: Option<PathClass>, remote_files_allowed: bool) -> bool {
    match active {
        None | Some(PathClass::Lan) | Some(PathClass::Usb) => true,
        Some(PathClass::Relay) => {
            mode == LinkMode::RelayOnly || (mode.allows_relay() && remote_files_allowed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(mode: LinkMode, active: Option<PathClass>) -> LinkPolicyView {
        LinkPolicyView {
            mode,
            active,
            lan_failures: 0,
            lan_sighting_age: None,
            relay_dwell: None,
            since_switch: None,
            since_probe: None,
            lan_probe_ok: None,
            remote_files_allowed: false,
        }
    }

    #[test]
    fn mode_names_survive_a_round_trip() {
        for mode in [LinkMode::Auto, LinkMode::LanPreferred, LinkMode::LanOnly, LinkMode::RelayOnly] {
            assert_eq!(LinkMode::from_storage(mode.as_str()), mode);
        }
        assert_eq!(LinkMode::from_storage(""), LinkMode::Auto);
        assert_eq!(LinkMode::from_storage("from_a_newer_build"), LinkMode::Auto);
        assert_eq!(LinkMode::default(), LinkMode::Auto);
    }

    #[test]
    fn path_classes_survive_a_round_trip() {
        for class in [PathClass::Lan, PathClass::Usb, PathClass::Relay] {
            assert_eq!(PathClass::from_storage(class.as_str()), Some(class));
            assert_eq!(class.is_local(), !class.is_relay());
        }
        assert_eq!(PathClass::from_storage(""), None);
    }

    #[test]
    fn direct_path_is_tried_first() {
        assert_eq!(decide_link(&view(LinkMode::Auto, None)), LinkDecision::DialLan);
        assert_eq!(decide_link(&view(LinkMode::LanPreferred, None)), LinkDecision::DialLan);
    }

    #[test]
    fn falls_back_only_after_repeated_failures() {
        let mut v = view(LinkMode::Auto, None);
        for _ in 0..LAN_FAILURE_THRESHOLD - 1 {
            v.lan_failures += 1;
            assert_eq!(decide_link(&v), LinkDecision::DialLan);
        }
        v.lan_failures += 1;
        assert_eq!(decide_link(&v), LinkDecision::DialRelay);
    }

    #[test]
    fn lan_only_never_uses_the_relay() {
        let mut v = view(LinkMode::LanOnly, None);
        v.lan_failures = 100;
        assert_eq!(decide_link(&v), LinkDecision::DialLan);
        v.active = Some(PathClass::Relay);
        assert_eq!(decide_link(&v), LinkDecision::ReturnToLan { drain: true });
        v.active = Some(PathClass::Usb);
        assert_eq!(decide_link(&v), LinkDecision::Stay);
    }

    #[test]
    fn relay_only_leaves_a_direct_session() {
        let v = view(LinkMode::RelayOnly, Some(PathClass::Lan));
        assert_eq!(decide_link(&v), LinkDecision::DialRelay);
        assert_eq!(decide_link(&view(LinkMode::RelayOnly, Some(PathClass::Relay))), LinkDecision::Stay);
    }

    #[test]
    fn a_healthy_local_session_is_left_alone() {
        for mode in [LinkMode::Auto, LinkMode::LanPreferred, LinkMode::LanOnly] {
            assert_eq!(decide_link(&view(mode, Some(PathClass::Lan))), LinkDecision::Stay);
            assert_eq!(decide_link(&view(mode, Some(PathClass::Usb))), LinkDecision::Stay);
        }
    }

    #[test]
    fn relay_holds_its_minimum_dwell() {
        let mut v = view(LinkMode::Auto, Some(PathClass::Relay));
        v.relay_dwell = Some(Duration::from_secs(10));
        v.lan_probe_ok = Some(true);
        assert_eq!(decide_link(&v), LinkDecision::Stay);
        v.relay_dwell = Some(LinkMode::Auto.min_relay_dwell());
        v.since_switch = Some(SWITCH_COOLDOWN);
        assert_eq!(decide_link(&v), LinkDecision::ReturnToLan { drain: true });
    }

    #[test]
    fn switch_cooldown_stops_flapping() {
        let mut v = view(LinkMode::Auto, Some(PathClass::Relay));
        v.relay_dwell = Some(Duration::from_secs(600));
        v.lan_probe_ok = Some(true);
        v.since_switch = Some(SWITCH_COOLDOWN - Duration::from_secs(1));
        assert_eq!(decide_link(&v), LinkDecision::Stay);
        v.since_switch = Some(SWITCH_COOLDOWN);
        assert_eq!(decide_link(&v), LinkDecision::ReturnToLan { drain: true });
    }

    #[test]
    fn probes_are_low_frequency_and_need_a_recent_sighting() {
        let mut v = view(LinkMode::Auto, Some(PathClass::Relay));
        v.relay_dwell = Some(Duration::from_secs(600));
        v.since_switch = Some(SWITCH_COOLDOWN);
        assert_eq!(decide_link(&v), LinkDecision::Stay); // no sighting
        v.lan_sighting_age = Some(Duration::from_secs(5));
        assert_eq!(decide_link(&v), LinkDecision::ProbeLan);
        v.since_probe = Some(Duration::from_secs(1));
        assert_eq!(decide_link(&v), LinkDecision::Stay);
        v.since_probe = Some(LinkMode::Auto.lan_probe_interval());
        assert_eq!(decide_link(&v), LinkDecision::ProbeLan);
        v.lan_sighting_age = Some(LAN_SIGHTING_MAX_AGE + Duration::from_secs(1));
        assert_eq!(decide_link(&v), LinkDecision::Stay);
    }

    #[test]
    fn a_failed_probe_waits_for_a_new_sighting() {
        let mut v = view(LinkMode::LanPreferred, Some(PathClass::Relay));
        v.relay_dwell = Some(Duration::from_secs(600));
        v.since_switch = Some(SWITCH_COOLDOWN);
        v.lan_sighting_age = Some(Duration::from_secs(1));
        v.lan_probe_ok = Some(false);
        assert_eq!(decide_link(&v), LinkDecision::Stay);
        v.lan_probe_ok = None;
        assert_eq!(decide_link(&v), LinkDecision::ProbeLan);
    }

    #[test]
    fn bulk_streams_are_parked_on_the_relay() {
        assert!(bulk_allowed(LinkMode::Auto, None, false));
        assert!(bulk_allowed(LinkMode::Auto, Some(PathClass::Lan), false));
        assert!(!bulk_allowed(LinkMode::Auto, Some(PathClass::Relay), false));
        assert!(bulk_allowed(LinkMode::Auto, Some(PathClass::Relay), true));
        assert!(!bulk_allowed(LinkMode::LanOnly, Some(PathClass::Relay), true));
        assert!(bulk_allowed(LinkMode::RelayOnly, Some(PathClass::Relay), false));
    }
}
