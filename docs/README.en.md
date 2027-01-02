<p align="center"><a href="../README.md">简体中文</a> | <b>English</b></p>

<div align="center">

<img src="../assets/brand/icon.svg" alt="" width="96" height="96">

# NexusLink

**Your Android phone and your PC, working as one device.**

Notifications, messages, calls, clipboard, files, photos, screen mirroring, and phone apps in their own windows. Supports Windows 10 (2004+), Windows 11, Linux, macOS (preview) and Android 8.0+. Local first, end-to-end encrypted, no account, no cloud.

[![Latest release](https://img.shields.io/github/v/release/u102l9/nexuslink?label=download)](https://github.com/u102l9/nexuslink/releases/latest)
[![Build](https://github.com/u102l9/nexuslink/actions/workflows/fork-build.yml/badge.svg)](https://github.com/u102l9/nexuslink/actions/workflows/fork-build.yml)
[![Apps: GPL-3.0-or-later](https://img.shields.io/badge/apps-GPL--3.0--or--later-blue)](../LICENSES/LICENSING.md)
[![Core: MPL-2.0](https://img.shields.io/badge/core-MPL--2.0-blue)](../LICENSES/LICENSING.md)

</div>

<p align="center">
  <img src="screenshots/desktop-glass-home.png" alt="Desktop Home" width="880">
</p>

## About NexusLink

> **Fork notice**: this is a second-development (fork) build of [NectarLink](https://github.com/thtbee/nectarlink), the original project: https://github.com/thtbee/nectarlink. It is renamed NexusLink. The original features and licenses belong to their authors; this repository only adds local customisation, LAN/relay modes, transfer compression and all-platform packaging. The app and system UI use the NexusLink name; the original name is kept here only to credit the source.

**Current version 0.0.1 · Package `com.nexus.link` · Repository https://github.com/u102l9/nexuslink**

NexusLink merges notifications, messages, clipboard, files, photos and screen mirroring into one app: install it once per device and everything nearby works together. Connections prefer the local network, are end-to-end encrypted, and need no account or cloud service.

This version adds:

- **Per-device LAN / relay mode**: remembers whether each device connects over the LAN or the public relay, editable at any time; falls back to the relay when a direct dial fails and returns to the LAN when it comes back, with a minimum dwell and a switch cooldown.
- **Less mobile data**: bulk transfers park on the relay and resume from the send queue and `.part` offsets once the LAN is back.
- **PC control that actually works**: Settings → Connection → "Own-screen security". With it off, a paired PC can share the screen and tap the app's own screens without a per-tap confirmation on the phone or an ADB-access proof; it stays on by default.
- **Ultra-low latency**: pointer, pen and key input goes over QUIC datagrams with a 1 ms replay tick, a 1000/s input ceiling and smaller datagram/congestion queues.
- **Compression and throughput tuning**: service-stream frames compress only after both peers negotiate `core.compress`; small frames and already-encoded formats are skipped, and chunks adapt to RTT, bandwidth and loss. BLAKE3 digests and resumable transfers still work on plain bytes.

Details in [Link mode, compression and chunk sizing](technical/link-mode.md); the [Getting started guide](guide/getting-started.md) covers installation.

## Which file to download

Every file in a Release is named `NexusLink-0.0.1-<platform>-<arch>.<ext>`; `SHA256SUMS.txt` has the checksums.

**On Windows**
- Most PCs (Intel / AMD, 64-bit Windows 10/11): **`NexusLink-0.0.1-windows-x64-setup.exe`**
- Snapdragon / ARM Windows devices: `NexusLink-0.0.1-windows-arm64-setup.exe`
- If unsure, take x64 and try arm64 only if it won't install. Files with `-cli` are command-line tools, not the desktop app.

**On Android**
- Most phones today (64-bit ARM): `NexusLink-0.0.1-android-armv8.apk`
- Older 32-bit ARM phones: `NexusLink-0.0.1-android-armv7.apk`
- If unsure: `NexusLink-0.0.1-android-universal.apk` (the full package with both ABIs, the largest file)

**Other platforms**
| Platform | File |
|---|---|
| macOS (Intel and Apple Silicon) | `NexusLink-0.0.1-macos-universal.dmg` |
| Linux x86_64 | `NexusLink-0.0.1-linux-x86_64.deb` / `.rpm` / `.AppImage` / `.tar.gz` |
| Linux aarch64 | Same, with `aarch64` instead of `x86_64` |
| CLI (optional) | `NexusLink-0.0.1-<platform>-<arch>-cli.tar.gz`, Linux also has `...-cli.tar.xz` |

One command on Linux (picks the right package and verifies its SHA-256):

```bash
curl -fsSL https://github.com/u102l9/nexuslink/releases/latest/download/install.sh | sh
```

Get them from [Releases](https://github.com/u102l9/nexuslink/releases/latest) or the [packaging workflow](https://github.com/u102l9/nexuslink/actions/workflows/fork-build.yml) artifacts.

## Build

```bash
git clone https://github.com/u102l9/nexuslink.git
cd nexuslink
cargo test -p nexuslink-protocol --lib
cargo build --release -p nexuslink-cli
```

`.github/workflows/fork-build.yml` builds every platform in one run: preparation → packaging (Windows / macOS / Linux / Android / CLI) → publishing. Publishing only happens on a manual run with `publish` checked; the same version replaces the previous Release.
