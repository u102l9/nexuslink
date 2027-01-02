// SPDX-License-Identifier: MPL-2.0
//! Per-device link mode: the app-facing API (docs/technical/link-mode.md).

use super::*;
use nexuslink_protocol::link::LinkMode;

impl Node {
    /// The mode the user chose for one paired device.
    pub fn link_mode(&self, peer: &DeviceId) -> LinkMode {
        self.shared.link_policy.mode(peer)
    }

    /// Changes one device's LAN/relay preference. Persisted with the peer,
    /// announced to connected peers, and acted on at once by its supervisor.
    pub async fn set_link_mode(&self, peer: DeviceId, mode: LinkMode) -> Result<()> {
        self.shared.store.set_link_mode(&peer, mode)?;
        if self.shared.link_policy.set_mode(&peer, mode) {
            if mode.allows_relay() {
                self.shared.enable_relay_fallback();
            }
            let update = HelloUpdate { link_mode: Some(mode), ..Default::default() };
            if let Ok(env) = Envelope::new(types::HELLO_UPDATE, &update) {
                self.shared.broadcast(env).await;
            }
            self.shared.wake_supervisor(&peer);
        }
        Ok(())
    }

    /// What the Connection Doctor shows: the choice, the active path, the last
    /// good one, and how much each path has carried.
    pub fn link_report(&self, peer: &DeviceId) -> crate::LinkReport {
        self.shared.link_policy.report(peer, &self.shared.store)
    }

    /// Records bytes sent/received over one path, for the doctor's counters.
    pub fn record_link_bytes(&self, peer: &DeviceId, path: nexuslink_protocol::link::PathClass, bytes: u64) {
        self.shared.link_policy.record_bytes(peer, &self.shared.store, path, bytes);
    }
}
