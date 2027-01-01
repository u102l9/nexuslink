// SPDX-License-Identifier: MPL-2.0
//! The frame codec for compressed service streams.
//!
//! A stream announces `core.compress` and a [`CompressionKind`] in its
//! `StreamHeader.comp`; only then do its frames use this framing. An older
//! peer keeps the plain `frame.rs` framing, so no compressed bytes ever reach
//! a build that couldn't read them.
//!
//! ```text
//! flag 0: [0][plain bytes]                        (not worth compressing)
//! flag 1: [1][plain_len: u32 LE][deflate bytes]  (RFC 1951, level fast)
//! ```
//!
//! `plain_len` is a hard ceiling for the decompressor, not a hint: a forged
//! or corrupt frame cannot make a reader allocate more than `MAX_FRAME_LEN`.
//! The BLAKE3 digests, `.part` offsets and the send queue all keep working on
//! **plain** bytes, so compression is invisible to resuming a transfer.

use std::io::{Read, Write};

use flate2::{Compression, read::DeflateDecoder, write::DeflateEncoder};
use nexuslink_protocol::compression::{
    CompressionKind, MAX_DECOMPRESSED_BYTES, MAX_WIRE_EXPANSION, should_compress,
};
use thiserror::Error;

/// Why a compressed frame couldn't be read. The caller closes the stream with
/// a protocol error; nothing here panics on peer-supplied bytes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CodecError {
    #[error("empty compressed frame")]
    Empty,
    #[error("unknown frame flag {0}")]
    BadFlag(u8),
    #[error("frame header is too short")]
    ShortHeader,
    #[error("declared plain length {0} is too large")]
    TooLarge(u32),
    #[error("could not decompress frame")]
    Decompress,
    #[error("decompressed length differs from the declared one")]
    LengthMismatch,
}

/// Whether frames on one service stream may be compressed, and what with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameCodec {
    /// `None` when the peer didn't announce `core.compress`: write and read
    /// plain `frame.rs` frames, without even a flag byte.
    pub kind: Option<CompressionKind>,
    /// A user setting or a low-power device may turn compression off while
    /// keeping the negotiation (and thus the flag byte) in place.
    pub enabled: bool,
}

impl FrameCodec {
    /// The codec for a stream whose header carried `comp` and whose peer
    /// announced `core.compress`.
    pub fn negotiated(enabled: bool) -> Self {
        FrameCodec { kind: Some(CompressionKind::Deflate), enabled }
    }

    /// The codec for an uncompressed (older) stream.
    pub fn plain() -> Self {
        FrameCodec { kind: None, enabled: false }
    }

    /// Whether this stream uses the flag-prefixed framing at all.
    pub fn framed(self) -> bool {
        self.kind.is_some()
    }

    /// Turns one plain frame payload into the bytes to write. `name` is the
    /// file name when the payload is a file chunk, used to skip encoded data.
    pub fn encode(self, plain: &[u8], name: &str) -> Vec<u8> {
        if !self.framed() {
            return plain.to_vec();
        }
        if !self.enabled || !should_compress(plain.len(), name, plain, true, true) {
            let mut out = Vec::with_capacity(plain.len() + 1);
            out.push(0);
            out.extend_from_slice(plain);
            return out;
        }
        let compressed = deflate(plain);
        // An incompressible frame goes out plain: a peer's bandwidth and our
        // CPU both lose otherwise. The flag byte buys us that choice per frame.
        let worth_it = (compressed.len() as f64) <= plain.len() as f64 * MAX_WIRE_EXPANSION
            && compressed.len() + 5 <= MAX_DECOMPRESSED_BYTES;
        if !worth_it {
            let mut out = Vec::with_capacity(plain.len() + 1);
            out.push(0);
            out.extend_from_slice(plain);
            return out;
        }
        let mut out = Vec::with_capacity(compressed.len() + 5);
        out.push(1);
        out.extend_from_slice(&(plain.len() as u32).to_le_bytes());
        out.extend_from_slice(&compressed);
        out
    }

    /// Reads one written frame payload back into plain bytes.
    pub fn decode(self, wire: &[u8]) -> Result<Vec<u8>, CodecError> {
        if !self.framed() {
            return Ok(wire.to_vec());
        }
        let (&flag, body) = wire.split_first().ok_or(CodecError::Empty)?;
        match flag {
            0 => {
                if body.len() > MAX_DECOMPRESSED_BYTES {
                    return Err(CodecError::TooLarge(body.len() as u32));
                }
                Ok(body.to_vec())
            }
            1 => {
                if body.len() < 4 {
                    return Err(CodecError::ShortHeader);
                }
                let plain_len = u32::from_le_bytes(body[..4].try_into().expect("four bytes")) as usize;
                if plain_len > MAX_DECOMPRESSED_BYTES {
                    return Err(CodecError::TooLarge(plain_len as u32));
                }
                let rest = &body[4..];
                let mut decoder = DeflateDecoder::new(rest).take(plain_len as u64 + 1);
                let mut plain = Vec::with_capacity(plain_len);
                decoder.read_to_end(&mut plain).map_err(|_| CodecError::Decompress)?;
                if plain.len() != plain_len {
                    return Err(CodecError::LengthMismatch);
                }
                Ok(plain)
            }
            other => Err(CodecError::BadFlag(other)),
        }
    }
}

/// Writes one service-stream frame through `codec`. A stream's header frame
/// itself is never compressed: the peer reads it plain to learn the codec.
pub async fn write_service_frame<W: tokio::io::AsyncWrite + Unpin>(
    writer: &mut W,
    plain: &[u8],
    name: &str,
    codec: FrameCodec,
) -> Result<(), nexuslink_protocol::ProtocolError> {
    let wire = codec.encode(plain, name);
    nexuslink_protocol::write_frame(writer, &wire).await
}

/// Reads one service-stream frame through `codec`; `None` at a clean end.
pub async fn read_service_frame<R: tokio::io::AsyncRead + Unpin>(
    reader: &mut R,
    codec: FrameCodec,
) -> Result<Option<Vec<u8>>, nexuslink_protocol::ProtocolError> {
    let Some(wire) = nexuslink_protocol::read_frame(reader).await? else { return Ok(None) };
    codec.decode(&wire).map(Some).map_err(|e| {
        nexuslink_protocol::ProtocolError::BadMessage(format!("compressed frame: {e}"))
    })
}

/// The codec for the frames after a header. Only a header that announced a
/// compression kind uses the flag-prefixed framing; an older peer's absent
/// field means byte-for-byte the old framing.
pub fn codec_from_header(comp: Option<CompressionKind>) -> FrameCodec {
    codec_for_stream(comp == Some(CompressionKind::Deflate), true)
}

fn deflate(plain: &[u8]) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
    // Writing to a Vec can't fail; a failure would leave us with the bytes
    // written so far, which the caller then rejects as not worth it.
    let _ = encoder.write_all(plain);
    encoder.finish().unwrap_or_default()
}

/// A resume offset has to land on a plain block boundary: each chunk is
/// compressed independently, so replaying from a non-aligned byte would
/// produce a different stream. The `.part` file holds plain bytes, so this is
/// only a matter of starting the next attempt a little earlier.
pub fn aligned_resume_offset(have: u64, block: usize) -> u64 {
    let block = block as u64;
    if block == 0 {
        return have;
    }
    have - have % block
}

/// Compression is most valuable on the relay (mobile data), but a LAN can
/// still use it for big text/CBOR frames. `enabled` carries the user setting
/// and any low-power/thermal decision from the platform.
pub fn codec_for_stream(negotiated: bool, enabled: bool) -> FrameCodec {
    if negotiated { FrameCodec::negotiated(enabled) } else { FrameCodec::plain() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexuslink_protocol::compression::{MAX_CHUNK, MIN_COMPRESS_BYTES};

    fn repetitive() -> Vec<u8> {
        b"nexuslink: a line of text that repeats ".repeat(MIN_COMPRESS_BYTES / 40 + 8)
    }

    #[test]
    fn plain_streams_keep_the_old_bytes() {
        let codec = FrameCodec::plain();
        let bytes = b"a CBOR envelope";
        assert!(!codec.framed());
        assert_eq!(codec.encode(bytes, ""), bytes);
        assert_eq!(codec.decode(bytes).unwrap(), bytes);
    }

    #[test]
    fn small_frames_keep_a_flag_and_their_bytes() {
        let codec = FrameCodec::negotiated(true);
        let bytes = b"short";
        let wire = codec.encode(bytes, "clip.txt");
        assert_eq!(wire[0], 0);
        assert_eq!(codec.decode(&wire).unwrap(), bytes);
    }

    #[test]
    fn repetitive_frames_shrink_and_come_back() {
        let codec = FrameCodec::negotiated(true);
        let plain = repetitive();
        let wire = codec.encode(&plain, "notes.txt");
        assert_eq!(wire[0], 1);
        assert!(wire.len() < plain.len() / 2, "wire {} vs plain {}", wire.len(), plain.len());
        assert_eq!(codec.decode(&wire).unwrap(), plain);
    }

    #[test]
    fn incompressible_frames_go_out_plain() {
        let codec = FrameCodec::negotiated(true);
        let mut seed = 0x1234_5678u32;
        let plain: Vec<u8> = (0..MIN_COMPRESS_BYTES)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 24) as u8
            })
            .collect();
        let wire = codec.encode(&plain, "data.bin");
        assert_eq!(wire[0], 0);
        assert_eq!(codec.decode(&wire).unwrap(), plain);
    }

    #[test]
    fn encoded_formats_are_left_alone() {
        let codec = FrameCodec::negotiated(true);
        let plain = repetitive();
        let mut jpeg = b"\xff\xd8\xff\xe0".to_vec();
        jpeg.extend_from_slice(&plain);
        let wire = codec.encode(&jpeg, "photo.jpg");
        assert_eq!(wire[0], 0);
        assert_eq!(codec.decode(&wire).unwrap(), jpeg);
    }

    #[test]
    fn a_disabled_codec_never_compresses() {
        let codec = FrameCodec::negotiated(false);
        let wire = codec.encode(&repetitive(), "notes.txt");
        assert_eq!(wire[0], 0);
    }

    #[test]
    fn a_forged_length_cannot_make_us_allocate_more_than_a_frame() {
        let codec = FrameCodec::negotiated(true);
        let mut wire = vec![1];
        wire.extend_from_slice(&(u32::MAX).to_le_bytes());
        wire.extend_from_slice(&[0x03, 0x00]);
        assert_eq!(codec.decode(&wire), Err(CodecError::TooLarge(u32::MAX)));
    }

    #[test]
    fn bad_frames_are_errors_not_panics() {
        let codec = FrameCodec::negotiated(true);
        assert_eq!(codec.decode(&[]), Err(CodecError::Empty));
        assert_eq!(codec.decode(&[2, 1, 2]), Err(CodecError::BadFlag(2)));
        assert_eq!(codec.decode(&[1, 0, 0]), Err(CodecError::ShortHeader));
        let mut wrong_len = vec![1];
        wrong_len.extend_from_slice(&100u32.to_le_bytes());
        wrong_len.extend_from_slice(&deflate(b"tiny"));
        assert_eq!(codec.decode(&wrong_len), Err(CodecError::LengthMismatch));
        assert_eq!(codec.decode(&[0; MAX_DECOMPRESSED_BYTES + 2]), Err(CodecError::TooLarge(MAX_DECOMPRESSED_BYTES as u32 + 1)));
    }

    #[test]
    fn resume_offsets_align_to_the_plain_chunk() {
        assert_eq!(aligned_resume_offset(0, MAX_CHUNK), 0);
        assert_eq!(aligned_resume_offset(MAX_CHUNK as u64 - 1, MAX_CHUNK), 0);
        assert_eq!(aligned_resume_offset(MAX_CHUNK as u64, MAX_CHUNK), MAX_CHUNK as u64);
        assert_eq!(aligned_resume_offset(MAX_CHUNK as u64 * 3 + 17, MAX_CHUNK), MAX_CHUNK as u64 * 3);
        assert_eq!(aligned_resume_offset(17, 0), 17);
    }
}
