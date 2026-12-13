//! Helpers for the 16-byte `file_id` header field of format version 7:
//! an RFC 4122 version-4 UUID stored as 16 raw bytes in canonical hex order.

use std::fmt;
use std::str::FromStr;

use crate::error::ReplayError;

/// Width of the header's `file_id` field, in bytes.
pub const FILE_ID_WIDTH: usize = 16;

/// A 16-byte RFC 4122 file identifier stored in canonical hex byte order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileId([u8; FILE_ID_WIDTH]);

impl FileId {
    /// Creates a [`FileId`] from 16 raw bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; FILE_ID_WIDTH]) -> Self {
        Self(bytes)
    }

    /// Creates a [`FileId`] from a byte slice, returning an error if its length is not 16.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, ReplayError> {
        if bytes.len() != FILE_ID_WIDTH {
            return Err(ReplayError::InvalidFileId(format!(
                "a file_id is {FILE_ID_WIDTH} bytes, got {}",
                bytes.len()
            )));
        }
        let mut arr = [0u8; FILE_ID_WIDTH];
        arr.copy_from_slice(bytes);
        Ok(Self(arr))
    }

    /// Returns a reference to the 16 raw bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; FILE_ID_WIDTH] {
        &self.0
    }

    /// Returns the 16 raw bytes by value.
    #[must_use]
    pub const fn into_bytes(self) -> [u8; FILE_ID_WIDTH] {
        self.0
    }

    /// Generates a new random RFC 4122 version-4 UUID using the OS RNG.
    pub fn generate() -> Result<Self, ReplayError> {
        generate_file_id()
    }

    /// Parses a hyphenated UUID string (any ASCII case) into a [`FileId`].
    pub fn parse(s: &str) -> Result<Self, ReplayError> {
        parse_file_id(s)
    }
}

impl fmt::Display for FileId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, &b) in self.0.iter().enumerate() {
            if i == 4 || i == 6 || i == 8 || i == 10 {
                f.write_str("-")?;
            }
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

impl FromStr for FileId {
    type Err = ReplayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_file_id(s)
    }
}

impl From<[u8; FILE_ID_WIDTH]> for FileId {
    fn from(bytes: [u8; FILE_ID_WIDTH]) -> Self {
        Self(bytes)
    }
}

impl From<&[u8; FILE_ID_WIDTH]> for FileId {
    fn from(bytes: &[u8; FILE_ID_WIDTH]) -> Self {
        Self(*bytes)
    }
}

impl From<&FileId> for FileId {
    fn from(id: &FileId) -> Self {
        *id
    }
}

impl From<FileId> for [u8; FILE_ID_WIDTH] {
    fn from(id: FileId) -> Self {
        id.0
    }
}

impl TryFrom<&[u8]> for FileId {
    type Error = ReplayError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        Self::from_slice(bytes)
    }
}

impl AsRef<[u8; FILE_ID_WIDTH]> for FileId {
    fn as_ref(&self) -> &[u8; FILE_ID_WIDTH] {
        &self.0
    }
}

impl AsRef<[u8]> for FileId {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for FileId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if serializer.is_human_readable() {
            serializer.serialize_str(&self.to_string())
        } else {
            self.0.serialize(serializer)
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for FileId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if deserializer.is_human_readable() {
            let s = String::deserialize(deserializer)?;
            parse_file_id(&s).map_err(serde::de::Error::custom)
        } else {
            <[u8; FILE_ID_WIDTH]>::deserialize(deserializer).map(Self)
        }
    }
}

/// Generates a new random RFC 4122 version-4 [`FileId`].
///
/// Use this when creating a brand-new recording or when deliberately upgrading
/// a version 5/6 file to version 7.
pub fn generate_file_id() -> Result<FileId, ReplayError> {
    let mut bytes = [0u8; FILE_ID_WIDTH];
    getrandom::fill(&mut bytes).map_err(|e| ReplayError::RandomGeneration(e.to_string()))?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC 4122 variant
    Ok(FileId(bytes))
}

/// Formats a [`FileId`] (or 16 raw bytes) as a canonical lowercase hyphenated
/// UUID string (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`).
#[must_use]
pub fn format_file_id(file_id: impl Into<FileId>) -> String {
    file_id.into().to_string()
}

/// Parses a hyphenated UUID string (any ASCII case) into a [`FileId`].
pub fn parse_file_id(file_id: &str) -> Result<FileId, ReplayError> {
    let b = file_id.as_bytes();
    if b.len() != 36 || b[8] != b'-' || b[13] != b'-' || b[18] != b'-' || b[23] != b'-' {
        return Err(ReplayError::InvalidFileId(format!(
            "{file_id:?}: expected a hyphenated UUID like \"123e4567-e89b-42d3-a456-426614174000\""
        )));
    }

    let mut out = [0u8; FILE_ID_WIDTH];
    let mut byte_idx = 0usize;
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'-' {
            i += 1;
            continue;
        }
        let hi = decode_hex_nibble(b[i]).ok_or_else(|| {
            ReplayError::InvalidFileId(format!("{file_id:?}: invalid hex character"))
        })?;
        let lo = decode_hex_nibble(b[i + 1]).ok_or_else(|| {
            ReplayError::InvalidFileId(format!("{file_id:?}: invalid hex character"))
        })?;
        out[byte_idx] = (hi << 4) | lo;
        byte_idx += 1;
        i += 2;
    }

    Ok(FileId(out))
}

const fn decode_hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
