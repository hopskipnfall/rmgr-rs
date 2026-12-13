use std::io::{Read, Write};

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;

use crate::error::ReplayError;

const MAX_PREALLOC_BYTES: usize = 16 * 1024 * 1024;

/// Compresses `data` as a zlib (RFC 1950) stream at the highest compression level.
pub fn deflate(data: &[u8]) -> Result<Vec<u8>, ReplayError> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder
        .write_all(data)
        .map_err(|e| ReplayError::Compress(e.to_string()))?;
    encoder
        .finish()
        .map_err(|e| ReplayError::Compress(e.to_string()))
}

/// Decompresses a zlib (RFC 1950) stream back into raw bytes.
pub fn inflate(data: &[u8]) -> Result<Vec<u8>, ReplayError> {
    let mut decoder = ZlibDecoder::new(data);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .map_err(|e| ReplayError::Decompress(e.to_string()))?;
    Ok(out)
}

/// Decompresses a zlib stream with a bounded read up to `expected_len + 1` bytes
/// so a malformed or zip-bomb stream cannot cause unbounded allocation.
pub(crate) fn inflate_exact(data: &[u8], expected_len: u32) -> Result<Vec<u8>, ReplayError> {
    if data.is_empty() {
        if expected_len == 0 {
            return Ok(Vec::new());
        }
        return Err(ReplayError::UncompressedLengthMismatch {
            declared: expected_len,
            actual: 0,
        });
    }

    let expected_usize = usize::try_from(expected_len).unwrap_or(usize::MAX);
    let cap = expected_usize.min(MAX_PREALLOC_BYTES);
    let limit = u64::from(expected_len).saturating_add(1);
    let mut decoder = ZlibDecoder::new(data).take(limit);
    let mut out = Vec::with_capacity(cap);
    decoder
        .read_to_end(&mut out)
        .map_err(|e| ReplayError::Decompress(e.to_string()))?;

    if out.len() != expected_usize {
        return Err(ReplayError::UncompressedLengthMismatch {
            declared: expected_len,
            actual: out.len(),
        });
    }

    Ok(out)
}
