// SPDX-License-Identifier: MPL-2.0

use super::*;

impl Shared {
    // ---- Per-device link policy (docs/technical/link-mode.md) ----

    /// The coarser class of the path a session to `peer` uses now.
    pub(crate) fn link_class(&self, peer: &DeviceId) -> Option<nexuslink_protocol::link::PathClass> {
        use nexuslink_protocol::link::PathClass;
        let session = self.session(peer)?;
        Some(match session.shown_path() {
            crate::ConnectionPath::Relay => PathClass::Relay,
            crate::ConnectionPath::Usb | crate::ConnectionPath::UsbNetwork => PathClass::Usb,
            _ => PathClass::Lan,
        })
    }

    /// Whether the policy lets this peer use a public path at all (a direct
    /// hole-punched/IPv6 one, or a relay). Both ends
    /// must agree: the side that lost the LAN dials through the relay, and the
    /// other has to accept that session. So every mode that allows a relay
    /// accepts one whenever the relay facility is up; when to *dial* it is
    /// the reconnect loop's decision. `LanOnly` never spends that traffic.
    pub(crate) fn link_allows_relay(&self, peer: &DeviceId) -> bool {
        use nexuslink_protocol::link::LinkMode;
        self.internet_on() && self.link_policy.mode(peer) != LinkMode::LanOnly
    }

    /// Whether the relays and internet lookups run: the master switch, or an
    /// automatic fallback asked for by a per-device mode (default `auto`).
    pub(crate) fn internet_on(&self) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        !self.usb_only() && (self.away_mode() || self.relay_fallback.load(Relaxed))
    }

    /// Brings up the relays, the pkarr/DNS lookups and the peer addresses the
    /// automatic public fallback needs, while running. Idempotent: called on
    /// network changes, mode changes and failed LAN dials.
    pub(crate) fn enable_relay_fallback(self: &Arc<Self>) {
        use std::sync::atomic::Ordering::Relaxed;
        if self.usb_only() || self.away_mode() || !self.link_policy.any_relay_capable() {
            return;
        }
        if self.relay_fallback.swap(true, Relaxed) {
            return;
        }
        tracing::info!("automatic public fallback: relays and internet lookups on");
        let shared = self.clone();
        self.runtime.spawn(async move {
            crate::node::endpoint::apply_internet_services(&shared).await;
            // Stored addresses kept with Away mode off were LAN-only; take the
            // others back so a dial can reach the peer from another network.
            if let Ok(peers) = shared.store.list_peers() {
                for peer in peers {
                    shared.remember_addrs(&peer.id, &peer.last_addrs);
                }
            }
        });
    }

    /// Stands the automatic fallback down once every device is local again.
    /// An explicit `set_away_mode(true)` keeps the internet services on.
    pub(crate) fn disable_relay_fallback(self: &Arc<Self>) {
        use std::sync::atomic::Ordering::Relaxed;
        if self.away_mode() || !self.relay_fallback.swap(false, Relaxed) {
            return;
        }
        tracing::info!("automatic public fallback: back to LAN only");
        self.close_disallowed(b"lan back", "automatic relay fallback ended");
        let shared = self.clone();
        self.runtime.spawn(async move { crate::node::endpoint::apply_internet_services(&shared).await });
    }

    /// Whether no device needs the public fallback any more. Keep it while a
    /// device is still offline or this one has no local network: that is
    /// exactly when the relay has to be ready for the next dial.
    pub(crate) fn trim_relay_fallback(self: &Arc<Self>) {
        use std::sync::atomic::Ordering::Relaxed;
        if self.away_mode() || !self.relay_fallback.load(Relaxed) || !self.local_network.load(Relaxed) {
            return;
        }
        let any_offline = self
            .store
            .list_peers()
            .unwrap_or_default()
            .into_iter()
            .any(|p| self.reconnects(&p.id) && self.session(&p.id).is_none());
        if any_offline || self.link_policy.any_relay_active() {
            return;
        }
        self.disable_relay_fallback();
    }

    /// The route label shown on Home (see `PairedDevice::route`). Reads the
    /// session's selected path: a relay stays a relay, while a direct IP path
    /// says whether it is on the LAN, a global IPv6 address, or a public
    /// (hole-punched) IPv4 one.
    pub(crate) fn link_route(&self, peer: &DeviceId) -> String {
        let label = |s: &str| s.to_owned();
        let Some(session) = self.session(peer) else {
            return match self.link(peer, None) {
                crate::LinkState::Connecting => label("connecting"),
                _ => label("offline"),
            };
        };
        match session.shown_path() {
            crate::ConnectionPath::Relay => label("relay"),
            crate::ConnectionPath::Usb => label("usb"),
            crate::ConnectionPath::UsbNetwork => label("usbnet"),
            crate::ConnectionPath::Bluetooth => label("bluetooth"),
            crate::ConnectionPath::Lan => match session.selected_direct_addr() {
                Some(addr) => {
                    let ip = addr.ip().to_canonical();
                    if ip.is_ipv6() && !crate::session::is_lan_ip(ip) {
                        label("ipv6")
                    } else if !crate::session::is_lan_ip(ip) && !ip.is_loopback() {
                        label("holepunch")
                    } else {
                        label("lan")
                    }
                }
                None => label("lan"),
            },
        }
    }

    /// One pass of the reconnect loop's path decision. Feeds the pure state
    /// machine from what the node already observes and applies what it says.
    pub(crate) fn link_policy_pass(self: &Arc<Self>, peer: &DeviceId) -> nexuslink_protocol::link::LinkDecision {
        use nexuslink_protocol::link::LinkDecision;
        let now = std::time::Instant::now();
        let lan_failures = lock(&self.dial_failures).get(peer).copied().unwrap_or(0);
        let sighting_age = lock(&self.lan_seen).get(peer).map(|(at, _)| now.saturating_duration_since(*at));
        let remote_files = self.toggle_on(peer, crate::storage::REMOTE_FILES_TOGGLE);
        let decision = self.link_policy.with(peer, |r| r.decide(now, lan_failures, sighting_age, remote_files));
        // Without a session the runtime's idea of the active path is stale,
        // except a relay we decided on but haven't reached yet: keep that
        // intent so the decision doesn't re-fire and wake the supervisor on
        // every pass, undoing its backoff.
        if self.session(peer).is_none() {
            self.link_policy.update(peer, |r| {
                if !r.active.is_some_and(nexuslink_protocol::link::PathClass::is_relay) {
                    r.active = None;
                }
            });
        }
        let mut changed = false;
        self.link_policy.update(peer, |r| changed = r.apply(decision, now));
        match decision {
            LinkDecision::ProbeLan => self.spawn_lan_probe(*peer),
            LinkDecision::ReturnToLan { .. } => {
                // Let in-flight streams end, then dial the direct path afresh.
                if let Some(session) = self.session(peer) {
                    session.close(CLOSE_NORMAL, b"returning to lan");
                }
                self.wake_supervisor(peer);
                self.trim_relay_fallback();
            }
            LinkDecision::DialRelay => {
                // The relay has to exist before this dial can use it.
                self.enable_relay_fallback();
                if changed {
                    self.wake_supervisor(peer);
                }
            }
            _ => {}
        }
        // Stand the automatic fallback down once nobody is on (or trying) the
        // relay, so an idle home-relay keepalive doesn't spend mobile data.
        self.trim_relay_fallback();
        decision
    }

    /// A payload-free direct dial while a relay session holds: only its
    /// success or failure is reported back to the policy, no data goes out.
    fn spawn_lan_probe(self: &Arc<Self>, peer: DeviceId) {
        let weak = Arc::downgrade(self);
        tokio::spawn(async move {
            let Some(shared) = weak.upgrade() else { return };
            let mut addr = EndpointAddr::new(match crate::public_key(&peer) {
                Ok(key) => key,
                Err(_) => return,
            });
            for ip in lock(&shared.lan_seen).get(&peer).map(|(_, addrs)| addrs.clone()).unwrap_or_default() {
                addr = addr.with_ip_addr(ip);
            }
            let reached = tokio::time::timeout(DIAL_TIMEOUT, shared.endpoint.connect(addr, ALPN_SESSION)).await;
            let ok = match reached {
                Ok(Ok(conn)) => {
                    // Only the reachability matters: don't let a handshake or a
                    // second session start on the other end for a probe.
                    conn.close(VarInt::from_u32(CLOSE_NORMAL), b"lan probe");
                    true
                }
                _ => false,
            };
            shared.link_policy.update(&peer, |r| {
                r.on_probe(ok);
                if !ok { r.on_dial_failed() }
            });
            if ok { shared.wake_supervisor(&peer); }
        });
    }

    /// Whether a bulk service stream may start for `peer` right now.
    pub(crate) fn link_bulk_allowed(&self, peer: &DeviceId) -> bool {
        nexuslink_protocol::link::bulk_allowed(
            self.link_policy.mode(peer),
            self.link_class(peer),
            self.toggle_on(peer, crate::storage::REMOTE_FILES_TOGGLE),
        )
    }

    /// The frame codec for service streams to `peer`: negotiated only when
    /// both ends announced `core.compress`.
    pub(crate) fn link_codec(&self, peer: &DeviceId) -> crate::compression::FrameCodec {
        let negotiated = self.we_offer(nexuslink_protocol::capabilities::CORE_COMPRESS)
            && self.offers(peer, nexuslink_protocol::capabilities::CORE_COMPRESS).unwrap_or(false);
        crate::compression::codec_for_stream(negotiated, true)
    }

    /// Blocks and read-ahead for bulk streams, from the measured link.
    pub(crate) fn link_chunk_plan(&self, peer: &DeviceId) -> nexuslink_protocol::compression::ChunkPlan {
        use std::time::Duration;
        let session = self.session(peer);
        let rtt = session.as_ref().map_or(Duration::from_millis(20), |s| {
            Duration::from_millis(u64::from(s.rtt_ms().max(1)))
        });
        let local = self.link_class(peer).is_none_or(|p| p.is_local());
        // QUIC's own estimate from the session, until diag.link measures more.
        nexuslink_protocol::compression::plan_chunks(rtt, 40 * 1024 * 1024, 0.0, local)
    }

    /// Accounts bytes for the Doctor's LAN/relay counters.
    pub(crate) fn link_note_bytes(&self, peer: &DeviceId, bytes: u64) {
        if let Some(path) = self.link_class(peer) {
            self.link_policy.record_bytes(peer, &self.store, path, bytes);
        }
    }
    /// Every connected device's session.
    pub fn live_sessions(&self) -> Vec<Arc<Session>> {
        lock(&self.sessions).values().filter(|s| s.is_alive()).cloned().collect()
    }

    /// Whether this device reconnects to `peer` by itself (see [`Node::set_reconnect`]).
    pub(crate) fn reconnects(&self, peer: &DeviceId) -> bool {
        self.store.toggle(peer, RECONNECT_TOGGLE).ok().flatten().unwrap_or(true)
    }

    /// Whether a device toggle (see [`features::DEVICE_TOGGLES`]) is on for
    /// `peer`; unknown toggles are off, and so is one that can't be read: the
    /// user may have turned it off.
    pub fn toggle_on(&self, peer: &DeviceId, toggle: &str) -> bool {
        match self.store.toggle(peer, toggle) {
            Ok(set) => set.or_else(|| features::toggle_default(toggle)).unwrap_or(false),
            Err(e) => {
                tracing::warn!(peer = %peer.short(), toggle, error = %e, "can't read a switch; taking it as off");
                false
            }
        }
    }

    /// What this device and `peer` are to each other: a phone or a PC.
    fn roles(&self, peer: &DeviceId) -> (Option<features::Role>, Option<features::Role>) {
        let here = features::role_of(&self.local.read().unwrap_or_else(|e| e.into_inner()).device);
        let there = self.store.peer(peer).ok().flatten().and_then(|p| features::role_of(&p.info));
        (here, there)
    }

    /// Whether this device takes message `t` from a device of `peer`'s kind.
    pub(crate) fn takes_message(&self, peer: &DeviceId, t: &str) -> bool {
        let (here, there) = self.roles(peer);
        features::takes_message(here, there, t)
            || (features::are_phones(here, there) && self.phone_screen_takes(peer, t))
    }

    /// Whether this device and `peer` are phones or tablets both.
    pub(crate) fn both_phones(&self, peer: &DeviceId) -> bool {
        let (here, there) = self.roles(peer);
        features::are_phones(here, there)
    }

    /// Whether this device takes a stream of service `svc` from a device of `peer`'s kind.
    pub(crate) fn takes_stream(&self, peer: &DeviceId, svc: &str) -> bool {
        let (here, there) = self.roles(peer);
        features::takes_stream(here, there, svc)
            || (features::are_phones(here, there) && self.phone_screen_takes_stream(peer, svc))
    }

    /// The capabilities this device offers right now.
    pub fn local_capabilities(&self) -> Vec<String> {
        self.local.read().unwrap_or_else(|e| e.into_inner()).capabilities()
    }

    /// Whether this device offers `cap` right now (checked per message, so it
    /// doesn't build the list).
    pub fn we_offer(&self, cap: &str) -> bool {
        self.local.read().unwrap_or_else(|e| e.into_inner()).offers(cap)
    }

    pub fn session(&self, peer: &DeviceId) -> Option<Arc<Session>> {
        lock(&self.sessions).get(peer).filter(|s| s.is_alive()).cloned()
    }

    /// Whether `peer` is connected over a link that carries files: any but Bluetooth.
    pub(crate) fn has_network_session(&self, peer: &DeviceId) -> bool {
        self.session(peer).is_some_and(|s| !s.on_bluetooth())
    }

    pub(in crate::node) fn set_link(&self, peer: DeviceId, link: LinkState) {
        self.say_link(peer, link, false);
    }

    /// [`Self::set_link`], said even when nothing in it changed if it's a `new_session`'s:
    /// one that replaced another can have the same path and round trip, and the apps learn
    /// of it only from this ([`Node::session_epoch`]).
    pub(in crate::node) fn say_link(&self, peer: DeviceId, link: LinkState, new_session: bool) {
        let before = lock(&self.links).insert(peer, link.clone());
        if new_session || before.as_ref() != Some(&link) {
            // The way a device is connected changed, not just its round trip.
            let route = |link: &LinkState| match link {
                LinkState::Online { path, .. } => Some(*path),
                _ => None,
            };
            if before.as_ref().map(route) != Some(route(&link)) {
                self.relay_scope.notify_one();
                self.proximity_link_changed(peer);
            }
            self.emit(NodeEvent::LinkChanged {
                device: peer,
                link,
                route: self.link_route(&peer),
            });
        }
    }

    pub fn link(&self, peer: &DeviceId, last_seen: Option<i64>) -> LinkState {
        lock(&self.links).get(peer).cloned().unwrap_or(LinkState::Offline { last_seen })
    }

    /// Publishes the session's current path and round-trip time, if it's
    /// still the peer's session (a replaced one has nothing to say).
    pub fn publish_online(&self, session: &Session) {
        self.say_online(session, false);
    }

    /// [`Self::publish_online`] for a session just registered.
    pub(in crate::node) fn publish_new_session(&self, session: &Session) {
        self.say_online(session, true);
    }

    fn say_online(&self, session: &Session, new_session: bool) {
        // Worked out first: it can read this device's networks, and everything that
        // looks for a session waits for the lock.
        let link = LinkState::Online { path: session.shown_path(), rtt_ms: session.rtt_ms() };
        let sessions = lock(&self.sessions);
        if sessions
            .get(&session.peer)
            .is_some_and(|current| std::ptr::eq(current.as_ref(), session) && current.is_alive())
        {
            self.say_link(session.peer, link, new_session);
        }
    }

    pub(crate) fn screen_interactive(&self) -> bool {
        self.screen_interactive.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Whether something here waits for `peer` to disconnect ([`Node::set_waits_for_disconnect`]).
    pub(crate) fn waits_for_disconnect(&self, peer: &DeviceId) -> bool {
        let waits = lock(&self.disconnect_waits);
        waits.any || waits.devices.contains(peer)
    }

    pub fn away_mode(&self) -> bool {
        self.away_mode.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn usb_only(&self) -> bool {
        self.usb_only.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Whether iroh's network checks can leave out every relay but the home
    /// relay: this is a phone or tablet, no pairing screen is open, and every
    /// auto-reconnecting paired device is connected over a local path.
    pub(crate) fn trims_relays(&self) -> bool {
        let mobile = matches!(
            self.local.read().unwrap_or_else(|e| e.into_inner()).device.kind,
            DeviceKind::Phone | DeviceKind::Tablet
        );
        if !mobile
            || self.discovery_fast.load(std::sync::atomic::Ordering::Relaxed)
            || self.pairing.is_hosting()
        {
            return false;
        }
        let Ok(peers) = self.store.list_peers() else { return false };
        let kept: Vec<DeviceId> = peers.into_iter().map(|p| p.id).filter(|id| self.reconnects(id)).collect();
        let paths: Vec<Option<ConnectionPath>> =
            kept.iter().map(|id| self.session(id).map(|s| s.shown_path())).collect();
        all_local(&paths)
    }

    /// The relays iroh checks the network against: the enabled ones, or only
    /// the home relay while [`Self::trims_relays`] (see
    /// [`RelaySettings::probe_scope`]).
    pub(in crate::node) fn relays_to_check(&self) -> RelayMap {
        let full = lock(&self.relay_settings).enabled_map(self.internet_on());
        if full.len() < 2 || !self.trims_relays() {
            return full;
        }
        let home = self.endpoint.home_relay_status().get().first().map(|relay| relay.url().clone());
        RelaySettings::probe_scope(full, home.as_ref())
    }

    pub(crate) fn is_allowed_peer_ip(&self, peer: &DeviceId, ip: std::net::IpAddr) -> bool {
        self.link_allows_relay(peer) || self.is_lan_peer_ip(peer, ip)
    }

    /// Whether `ip` reaches `peer` on this network (`session::is_lan_peer_ip`),
    /// from the addresses `peer` last announced over mDNS here.
    pub(crate) fn is_lan_peer_ip(&self, peer: &DeviceId, ip: std::net::IpAddr) -> bool {
        crate::session::is_lan_ip(ip)
            || lock(&self.lan_seen)
                .get(peer)
                .is_some_and(|(_, announced)| crate::session::is_lan_peer_ip(ip, announced))
            || crate::session::is_on_own_link(ip, &self.own_networks())
    }

    /// This device's own networks: the address and prefix of each interface
    /// that's up, from the OS (never the outside address a relay sees). Sessions
    /// ask on every heartbeat, so the list is shared rather than copied.
    pub(crate) fn own_networks(&self) -> Arc<[netdev::ipnet::IpNet]> {
        Arc::clone(&self.local_nets.recent().ips)
    }

    /// The routers this device's default interface sends through (an IPv4
    /// and an IPv6 one, usually), from the OS. Empty when the OS doesn't say.
    /// Can take seconds ([`crate::usb_net::LocalNetworks::get`]).
    pub(crate) fn default_gateways(&self) -> Vec<crate::session::Gateway> {
        self.local_nets.get(crate::usb_net::LIVE_FRESH).gateways.clone()
    }

    /// The cached [`own_networks`](Self::own_networks) (and the gateways and USB
    /// networks read with them) are out of date: they're read from the OS again.
    pub(crate) fn forget_own_networks(&self) {
        self.local_nets.forget();
    }

    /// The kinds of path a connection has (relay, usb, v4-private, v6-global
    /// and so on), for logs: never the addresses.
    pub(crate) fn path_kinds(&self, conn: &Connection) -> String {
        let kinds: Vec<&str> = conn
            .paths()
            .iter()
            .map(|p| {
                if p.is_relay() {
                    return "relay";
                }
                match p.remote_addr() {
                    iroh::TransportAddr::Ip(addr) if self.is_usb_addr(addr) => "usb",
                    iroh::TransportAddr::Ip(addr) => crate::session::address_kind(addr.ip()),
                    _ => "other",
                }
            })
            .collect();
        if kinds.is_empty() { "none".to_owned() } else { kinds.join(",") }
    }

    /// Whether `ip` is the peer's address on this network, strictly enough to unlock a
    /// PC with: a private, link-local or loopback address on one of this device's own
    /// networks (never a tailnet or CGNAT one, nor one behind a VPN), or one the peer announced over mDNS here that's also on one of this
    /// device's own subnets. An address announced here once but reached later from
    /// elsewhere (a phone's mobile data address) doesn't count. Nothing does between a
    /// network change and the reading after it, so wait for that first
    /// ([`crate::usb_net::LocalNetworks::settled`]).
    pub(crate) fn is_unlock_local_ip(&self, peer: &DeviceId, ip: std::net::IpAddr) -> bool {
        self.local_nets.unchanged().is_some_and(|now| self.is_local_ip_on(peer, ip, &now.nets))
    }

    /// [`Self::is_unlock_local_ip`] by the networks as last read, for what only shows or
    /// guesses where the peer is.
    pub(crate) fn seems_local_ip(&self, peer: &DeviceId, ip: std::net::IpAddr) -> bool {
        self.is_local_ip_on(peer, ip, &self.local_nets.recent().nets)
    }

    fn is_local_ip_on(
        &self,
        peer: &DeviceId,
        ip: std::net::IpAddr,
        nets: &[crate::usb_net::LocalNet],
    ) -> bool {
        let ip = ip.to_canonical();
        if crate::session::is_private_lan_ip(ip) {
            return crate::usb_net::on_own_network(ip, nets);
        }
        if crate::session::is_tailnet_ip(ip) {
            return false;
        }
        let announced = lock(&self.lan_seen)
            .get(peer)
            .is_some_and(|(_, addrs)| addrs.iter().any(|a| a.ip().to_canonical() == ip));
        announced
            && self.endpoint.addr().ip_addrs().any(|own| {
                let own = own.ip().to_canonical();
                !own.is_loopback() && crate::session::is_same_subnet(own, ip)
            })
    }

    /// Whether `conn` may stay, on the network as it is now. Waits for that to be read.
    pub(crate) async fn is_connection_allowed(&self, conn: &Connection) -> bool {
        self.local_nets.settled().await;
        if let Some(allowed) = self.connection_allowed_by(conn, None) {
            return allowed;
        }
        // Fresher: the hotspot check (`is_current_gateway`) admits a peer at
        // this router, and on a Mac nothing reports joining a new network.
        let live = self.local_nets.within(crate::usb_net::LIVE_FRESH).await;
        self.connection_allowed_by(conn, Some(&live.gateways)).unwrap_or(false)
    }

    /// [`Self::is_connection_allowed`] by the networks as last read, for right after that
    /// was asked.
    pub(crate) fn is_connection_still_allowed(&self, conn: &Connection) -> bool {
        self.connection_allowed_by(conn, Some(&self.local_nets.recent().gateways)).unwrap_or(false)
    }

    /// Closes the sessions this device doesn't allow any more: at once where that's
    /// certain, the others once the networks were read.
    pub(crate) fn close_disallowed(self: &Arc<Self>, reason: &'static [u8], why: &'static str) {
        for session in self.live_sessions() {
            let close = move |session: &Session| {
                tracing::info!(peer = %session.peer.short(), why, "closing a session that isn't allowed any more");
                session.close(CLOSE_NORMAL, reason);
            };
            if self.connection_allowed_by(&session.conn, None) == Some(false) {
                close(&session);
                continue;
            }
            let shared = self.clone();
            self.runtime.spawn(async move {
                if !shared.is_connection_allowed(&session.conn).await {
                    close(&session);
                }
            });
        }
    }

    /// Whether `conn` is allowed with `gateways` as this device's routers. `None` when it
    /// depends on them and they weren't given.
    fn connection_allowed_by(
        &self,
        conn: &Connection,
        gateways: Option<&[crate::session::Gateway]>,
    ) -> Option<bool> {
        if self.usb_only() {
            return Some(self.runs_on_cable(conn));
        }
        let peer = crate::device_id(&conn.remote_id());
        if self.link_allows_relay(&peer) || self.is_usb_connection(conn) {
            return Some(true);
        }
        // Any direct LAN (or USB) path will do: a connection often reports its
        // relay path first while the direct one comes up.
        let direct: Vec<SocketAddr> = conn
            .paths()
            .iter()
            .filter(|p| !p.is_relay())
            .filter_map(|p| match p.remote_addr() {
                iroh::TransportAddr::Ip(addr) => Some(*addr),
                _ => None,
            })
            .collect();
        let (usb, ip): (Vec<SocketAddr>, Vec<SocketAddr>) =
            direct.into_iter().partition(|a| self.is_usb_addr(a));
        if usb.iter().any(|a| self.is_usb_addr_for(&peer, a)) {
            return Some(true);
        }
        if ip.is_empty() {
            return Some(false);
        }
        // On the peer's hotspot, iroh keeps one direct path and may pick the
        // peer's mobile address over its hotspot one; that path still goes
        // straight to the peer, as its router (#945).
        let note_router = |gateways: &[crate::session::Gateway]| {
            if let Some(gateway) = ip.iter().find_map(|a| crate::session::gateway_at(a.ip(), gateways)) {
                lock(&self.router_peers).insert(peer, gateway);
            }
        };
        // The heartbeat asks this every few seconds: a reading that's a while old does
        // for an address that's allowed anyway.
        if ip.iter().any(|a| self.is_allowed_peer_ip(&peer, a.ip())) {
            note_router(&self.local_nets.recent().gateways);
            return Some(true);
        }
        let gateways = gateways?;
        note_router(gateways);
        let seen = lock(&self.router_peers).get(&peer).copied();
        Some(seen.is_some_and(|g| crate::session::is_current_gateway(&g, gateways)))
    }

    pub(crate) async fn wait_connection_allowed(&self, conn: &Connection) -> bool {
        let peer = crate::device_id(&conn.remote_id());
        if !self.usb_only() && (self.link_allows_relay(&peer) || self.is_usb_connection(conn)) {
            return true;
        }
        // Up to 200 ms for a direct path, not just for the first path of any kind; the
        // cable's can come up a while after one over Wi-Fi (`path_choice`).
        for _ in 0..if self.usb_only() { 200 } else { 20 } {
            if self.is_connection_allowed(conn).await {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        self.is_connection_allowed(conn).await
    }

    /// Our direct addresses, for pairing links. Waits briefly for the
    /// endpoint to learn them right after startup; if no non-loopback
    /// interface is up yet (e.g. right after a PC restart while Wi-Fi is still
    /// associating), falls back to `127.0.0.1:<port>` from the bound socket.
    pub async fn direct_addrs(&self) -> Vec<SocketAddr> {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            let addrs: Vec<SocketAddr> = self
                .endpoint
                .addr()
                .ip_addrs()
                .copied()
                .filter(|a| self.internet_on() || self.away_mode() || self.is_pairing_addr(a.ip()))
                .collect();
            if addrs.iter().any(|a| !crate::loopback::is_this_computer(a.ip()))
                || tokio::time::Instant::now() >= deadline
            {
                if !addrs.is_empty() {
                    return addrs;
                }
                return self
                    .bound_v4_port()
                    .map(|port| vec![SocketAddr::from(([127, 0, 0, 1], port))])
                    .unwrap_or_default();
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }

    /// Whether a pairing link may name `ip`: a LAN address, or one of this
    /// device's own interface addresses on a network outside the private
    /// ranges (#774), so a phone there can reach it. Never the outside address
    /// a relay reports. With the internet services on, a global address on one
    /// of our own networks is a direct candidate too.
    fn is_pairing_addr(&self, ip: std::net::IpAddr) -> bool {
        crate::session::is_lan_ip(ip)
            || self.own_networks().iter().any(|net| {
                net.addr().to_canonical() == ip.to_canonical()
                    && crate::session::is_on_own_link(ip, std::slice::from_ref(net))
            })
    }
}
