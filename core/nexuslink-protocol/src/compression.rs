// SPDX-License-Identifier: MPL-2.0
//! Compression negotiation and the pure rules for frame/chunk sizing.
//!
//! The codec itself (flate2) lives in `nexuslink_core::compression`. Here are
//! only the names both ends must agree on and the decisions that are testable
//! without I/O, like `frame.rs` and `video.rs`. Specified in
//! `docs/technical/link-mode.md`.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// What a service stream's frames are compressed with, announced in the
/// stream's [`super::messages::StreamHeader`] `comp` field. Absent means the
/// old, uncompressed framing: an older peer never sees a compressed frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompressionKind {
    /// Raw DEFLATE (flate2, RFC 1951), level `fast`. No new dependency and
    /// cheap enough for a phone; a dictionary-based zstd codec can replace it
    /// later without changing the negotiation.
    Deflate,
}

impl CompressionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CompressionKind::Deflate => "deflate",
        }
    }
}

/// Frames below this aren't worth a DEFLATE block: on short CBOR envelopes the
/// header costs more than it saves and adds a compression round-trip of latency.
pub const MIN_COMPRESS_BYTES: usize = 4 * 1024;

/// A compressed frame's payload must not be larger than the plain one by more
/// than this ratio; otherwise the plain bytes are sent (flag 0). Keeps an
/// incompressible frame from costing bandwidth *and* CPU.
pub const MAX_WIRE_EXPANSION: f64 = 0.98;

/// Hard ceiling for one decompressed frame, in case a peer sends a forged
/// `plain_len`. Equals `MAX_FRAME_LEN`, so a compressed frame can never make a
/// reader hold more than an uncompressed one already could.
pub const MAX_DECOMPRESSED_BYTES: usize = 1 << 20;

/// `noq-proto` is held on `~1.3` on purpose: 1.4's receiver drops a connection
/// once more than 1024 chunks sit uncompacted (see the workspace `Cargo.toml`).
/// Chunk sizing must never let the outstanding chunk count reach that.
pub const MAX_INFLIGHT_CHUNKS: usize = 1024;

/// Whether a frame of `size` plain bytes whose first bytes are `head` and whose
/// file name is `name` should be compressed. `negotiated` says both ends
/// announced `core.compress`; `mode_allows` lets a UI setting turn it off.
///
/// Already-encoded payloads (JPEG/PNG, H.264/HEVC, Opus, MP4, ZIP/APK, fonts)
/// are skipped by magic bytes first and by name second: compressing them burns
/// a phone's battery and usually makes them bigger.
pub fn should_compress(size: usize, name: &str, head: &[u8], negotiated: bool, mode_allows: bool) -> bool {
    negotiated && mode_allows && size >= MIN_COMPRESS_BYTES && !is_encoded_payload(name, head)
}

/// Whether `name` or the first bytes of a payload say it is already encoded.
pub fn is_encoded_payload(name: &str, head: &[u8]) -> bool {
    if is_encoded_magic(head) {
        return true;
    }
    let lower = name.rsplit('/').next().unwrap_or(name).to_ascii_lowercase();
    const EXTENSIONS: &[&str] = &[
        ".jpg", ".jpeg", ".png", ".gif", ".webp", ".heic", ".heif", ".avif", ".mp4", ".m4a", ".m4v",
        ".mov", ".mkv", ".webm", ".mp3", ".aac", ".ogg", ".opus", ".flac", ".zip", ".apk", ".aar",
        ".jar", ".gz", ".xz", ".zst", ".7z", ".rar", ".pdf", ".woff", ".woff2", ".ttf", ".otf",
        ".h264", ".h265", ".hevc", ".part",
    ];
    EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}

/// Magic bytes of formats whose bytes are already compressed or entropy-coded.
fn is_encoded_magic(head: &[u8]) -> bool {
    const MAGICS: &[&[u8]] = &[
        b"\x89PNG\r\n\x1a\n",
        b"\xff\xd8\xff",        // JPEG
        b"GIF87a",
        b"GIF89a",
        b"RIFF",                // WebP / AVI / WAV containers
        b"OggS",                // Ogg / Opus
        b"ID3",                 // MP3
        b"PK\x03\x04",          // ZIP / APK / JAR
        b"\x1f\x8b",            // gzip
        b"\xfd7zXZ\x00",        // xz
        b"\x28\xb5\x2f\xfd",    // zstd
        b"\x1f\x9d",            // compress (.Z)
        b"%PDF",
        b"wOFF",
        b"wOF2",
        b"\x00\x01\x00\x00",   // TTF
        b"OTTO",
        b"\x1a\x45\xdf\xa3",   // Matroska / WebM
    ];
    MAGICS.iter().any(|magic| head.starts_with(magic))
        // ISO BMFF (MP4/HEIC/MOV): 'ftyp' at offset 4.
        || (head.len() >= 8 && &head[4..8] == b"ftyp")
        // H.264/HEVC Annex B start code.
        || head.starts_with(&[0, 0, 0, 1])
}

/// How big the blocks of one bulk stream should be, and how many may be in
/// flight, for a link with `rtt`, a measured `bytes_per_sec` and `loss` (0..1).
/// A pure function so the tuning is tested without a socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkPlan {
    /// Plain bytes per chunk.
    pub chunk: usize,
    /// Chunks that may be outstanding (read-ahead / write buffer).
    pub max_inflight: usize,
}

/// Smallest and largest usable chunk. The upper bound is [`MAX_DECOMPRESSED_BYTES`]
/// and `transfer::BLOCK` (1 MiB), so compression never changes the `.part`
/// resume offsets.
pub const MIN_CHUNK: usize = 64 * 1024;
pub const MAX_CHUNK: usize = 1 << 20;

pub fn plan_chunks(rtt: Duration, bytes_per_sec: u64, loss: f64, local: bool) -> ChunkPlan {
    // Bandwidth-delay product, capped so a fast LAN doesn't hold a megabyte
    // per stream in memory for no gain.
    let bdp = (bytes_per_sec as f64 * rtt.as_secs_f64()).max(0.0) as u64;
    let target = (bdp / 4).clamp(MIN_CHUNK as u64, MAX_CHUNK as u64) as usize;
    // Loss favours smaller chunks: less to resend, and fewer half-filled
    // writes. A relay link stays conservative too, it costs mobile data.
    let target = if loss > 0.02 { target / 2 } else { target }.max(MIN_CHUNK);
    let target = if local { target } else { target.min(256 * 1024) };
    // Round up to 64 KiB so chunks align with the sender's read-ahead and the
    // receiver's write buffer, and don't fragment QUIC packets oddly.
    let chunk = target.div_ceil(MIN_CHUNK).saturating_mul(MIN_CHUNK).clamp(MIN_CHUNK, MAX_CHUNK);
    let max_inflight = (if local { 8 } else { 4 }).min(MAX_INFLIGHT_CHUNKS);
    ChunkPlan { chunk, max_inflight }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compression_kind_is_a_wire_name() {
        assert_eq!(CompressionKind::Deflate.as_str(), "deflate");
    }

    #[test]
    fn small_frames_and_unnegotiated_peers_are_never_compressed() {
        let text = b"a long run of text that repeats and repeats and repeats";
        assert!(!should_compress(MIN_COMPRESS_BYTES - 1, "notes.txt", text, true, true));
        assert!(!should_compress(MIN_COMPRESS_BYTES, "notes.txt", text, false, true));
        assert!(!should_compress(MIN_COMPRESS_BYTES, "notes.txt", text, true, false));
        assert!(should_compress(MIN_COMPRESS_BYTES, "notes.txt", text, true, true));
    }

    #[test]
    fn encoded_payloads_are_skipped_by_magic_and_by_name() {
        assert!(is_encoded_payload("photo.jpg", b""));
        assert!(is_encoded_payload("photo.jpg", b"\x89PNG\r\n\x1a\n"));
        assert!(is_encoded_payload("clip.mp4", b"\x00\x00\x00\x18ftypisom"));
        assert!(is_encoded_payload("stream", b"\x00\x00\x00\x01\x67"));
        assert!(is_encoded_payload("app.apk", b"PK\x03\x04"));
        assert!(!is_encoded_payload("notes.txt", b"hello world"));
        assert!(!is_encoded_payload("photos/2026/IMG_1.DNG", b"II*\x00"));
    }

    #[test]
    fn chunk_plan_stays_within_bounds() {
        for (ms, bps, loss, local) in [
            (1, 100 * 1024 * 1024, 0.0, true),
            (50, 10 * 1024 * 1024, 0.0, true),
            (200, 1024 * 1024, 0.05, false),
            (800, 64 * 1024, 0.2, false),
            (0, 0, 0.0, false),
        ] {
            let plan = plan_chunks(Duration::from_millis(ms), bps, loss, local);
            assert!((MIN_CHUNK..=MAX_CHUNK).contains(&plan.chunk));
            assert_eq!(plan.chunk % MIN_CHUNK, 0);
            assert!(plan.max_inflight <= MAX_INFLIGHT_CHUNKS);
        }
    }

    #[test]
    fn a_fast_local_link_gets_bigger_chunks_than_a_lossy_relay() {
        let lan = plan_chunks(Duration::from_millis(20), 200 * 1024 * 1024, 0.0, true);
        let relay = plan_chunks(Duration::from_millis(200), 1024 * 1024, 0.05, false);
        assert!(lan.chunk > relay.chunk);
        assert!(lan.max_inflight > relay.max_inflight);
    }

    #[test]
    fn decompression_ceiling_matches_the_frame_limit() {
        assert_eq!(MAX_DECOMPRESSED_BYTES, super::super::MAX_FRAME_LEN);
    }
}
