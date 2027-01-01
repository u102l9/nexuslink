# Link mode, compression and chunk sizing

How NexusLink keeps a paired device on the local network when it can, and
spends as little mobile data as it must when it can't. Current version 0.0.1,
package `com.nexus.link`.

## Per-device modes

`nexuslink_protocol::link::LinkMode` is stored per peer in `peers.link_mode`
(schema v19, default `auto`, which is what every device paired before v19
becomes). Four values:

| Mode | Direct (LAN/USB) | Relay | Automatic return |
|---|---|---|---|
| `auto` (default) | first | after 3 failed direct dials | yes, after a 60 s dwell |
| `lan_preferred` | first | after 3 failed direct dials | yes, after a 15 s dwell |
| `lan_only` | only | never | leaves a relay session at once |
| `relay_only` | never | always | no |

`auto` and `lan_preferred` probe the LAN every 30 s / 10 s while on the relay,
but only when mDNS saw the peer in the last 90 s; a probe is one payload-free
dial, not a state resync. A successful probe moves the session back after a
120 s switch cooldown (`SWITCH_COOLDOWN`, the same cadence as the reconnect
loop's wake cooldown). Failures, dwell and cooldown stop a Wi-Fi that comes and
goes from making the two ends re-greet and send their whole state repeatedly.

The choice is local: `hello.link_mode` and `hello.update.link_mode` are optional
advertisements for the other side's decisions. An older build ignores the
unknown fields (serde ignores extra fields in the CBOR body) and behaves as
`auto`. `nexuslink_core::link_policy::LinkPolicy` holds the process-local
timers and counters; `Node::set_link_mode` writes the choice, refreshes the
peer cache, broadcasts `hello.update` and wakes that peer's supervisor.

`peers.last_good_path` and `link_stats` (LAN vs relay bytes) feed the Connection
Doctor. The mode and the last good path survive re-pairing and restarts; the
runtime timers do not.

## Bulk streams on the relay

`link::bulk_allowed` parks large streams (`files`, `photos`, `storage`,
`backup`, `mirror`) on a relay session unless `remote_files` is allowed for the
peer, or the user explicitly chose `relay_only`. The send queue and `.part`
offsets resume them after the link comes back to the LAN. The security model's
rule that `storage` without `remote_files` is blocked on `ConnectionPath::Relay`
is unchanged.

## Compression

`core.compress` is a capability both peers announce. Only then does a service
stream set `StreamHeader.comp = "deflate"`; older peers keep the plain
`frame.rs` framing, so compressed bytes never reach a build that can't read
them. Frames on such a stream are:

```text
flag 0: [0][plain bytes]
flag 1: [1][plain_len: u32 LE][RFC 1951 DEFLATE, level fast]
```

- Frames under 4 KiB aren't compressed (latency costs more than it saves).
- Already-encoded payloads are skipped by magic bytes and file extension:
  JPEG/PNG/WebP/HEIC, H.264/HEVC, Opus/MP3/AAC, MP4/MKV, ZIP/APK, fonts, PDF.
- A frame that would grow by more than 2% goes out plain (flag 0).
- `plain_len` caps the decompressor at `MAX_FRAME_LEN` (1 MiB); a wrong
  declared length or a corrupt stream is a `CodecError`, not a panic.

`nexuslink_core::compression::FrameCodec` implements it. **BLAKE3 digests,
`.part` offsets and the send queue all work on plain bytes**: compression is
invisible to resuming a transfer. A resume offset is aligned down to a plain
chunk boundary by `aligned_resume_offset`.

## Chunk sizing and throughput

`compression::plan_chunks(rtt, bytes_per_sec, loss, local)` computes a 64 KiB–
1 MiB chunk from a quarter of the bandwidth-delay product, halves it on lossy
links and caps relay chunks lower, with 8/4 chunks in flight (local/relay).
That stays far below `noq-proto` 1.3's 1024-chunk limit — the reason the
workspace pins `~1.3` (`Cargo.toml`), and why compression must not split blocks
into tiny chunks. Control frames keep `MAX_FRAME_LEN = 1 MiB`; video packets
keep their 8 MiB ceiling and are never compressed.

## Where things live

| Concern | File |
|---|---|
| Modes, path classes, pure decision | `core/nexuslink-protocol/src/link.rs` |
| Compression names, chunk plan | `core/nexuslink-protocol/src/compression.rs` |
| Frame codec | `core/nexuslink-core/src/compression.rs` |
| Runtime state, per-device counters | `core/nexuslink-core/src/link_policy.rs` |
| Schema migration, storage methods | `core/nexuslink-core/src/store/{schema,rows,peers}.rs` |
| Capability registry | `docs/protocol/capabilities.json`, `capabilities.rs` |
| Build/test | `.github/workflows/fork-build.yml` |
