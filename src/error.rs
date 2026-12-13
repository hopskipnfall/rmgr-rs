use std::fmt;
use thiserror::Error;

/// Errors returned when parsing, validating, querying, or serializing `.rmgr` files.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ReplayError {
    /// The input buffer ended before the expected header or compressed stream length.
    #[error("file is truncated: {0}")]
    Truncated(String),

    /// The first four bytes were not `"RMGR"`.
    #[error("bad magic bytes: expected \"RMGR\", got \"{}\"", format_magic(.0))]
    BadMagic([u8; 4]),

    /// The container format version byte is outside the supported range (`5..=7`).
    #[error("unsupported format version {0}: this crate supports versions 5-7")]
    UnsupportedVersion(u8),

    /// Zlib decompression of the event stream failed.
    #[error("failed to decompress event stream: {0}")]
    Decompress(String),

    /// Zlib compression of the event stream failed.
    #[error("failed to compress event stream: {0}")]
    Compress(String),

    /// The header's `uncompressed_length` did not match the decompressed byte count.
    #[error(
        "header declares uncompressed_length {declared}, but decompressing the event stream produced {actual} bytes"
    )]
    UncompressedLengthMismatch {
        /// Byte length declared in the file header.
        declared: u32,
        /// Actual byte length produced by inflating the compressed stream.
        actual: usize,
    },

    /// The decompressed event stream contained zero bytes.
    #[error("decompressed event stream is empty")]
    EmptyEventStream,

    /// The decompressed event stream violated the `.rmgr` wire format.
    #[error("malformed event stream: {0}")]
    MalformedStream(String),

    /// A `file_id` string or slice was not a valid 16-byte / hyphenated UUID.
    #[error("invalid file_id: {0}")]
    InvalidFileId(String),

    /// Generating random bytes via the OS RNG failed.
    #[error("failed to generate random bytes for file_id: {0}")]
    RandomGeneration(String),

    /// Serialization failed due to invalid or conflicting replay data.
    #[error("serialization error: {0}")]
    Serialization(String),

    /// An underlying I/O error occurred while reading from a stream.
    #[error("I/O error: {0}")]
    Io(String),
}

fn format_magic(bytes: &[u8; 4]) -> String {
    let mut out = String::with_capacity(4);
    for &b in bytes {
        if b.is_ascii_graphic() || b == b' ' {
            out.push(char::from(b));
        } else {
            let _ = fmt::Write::write_fmt(&mut out, format_args!("\\x{b:02x}"));
        }
    }
    out
}
