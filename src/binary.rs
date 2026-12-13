use crate::error::ReplayError;

/// Bounds-checked little-endian binary reader over an immutable byte slice.
pub(crate) struct BinaryReader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> BinaryReader<'a> {
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    pub(crate) const fn position(&self) -> usize {
        self.offset
    }

    #[cfg(test)]
    pub(crate) const fn len(&self) -> usize {
        self.bytes.len()
    }

    pub(crate) const fn has_more(&self) -> bool {
        self.offset < self.bytes.len()
    }

    fn require(&self, size: usize) -> Result<usize, ReplayError> {
        let end = self.offset.checked_add(size).ok_or_else(|| {
            ReplayError::MalformedStream(format!(
                "offset overflow reading {size} byte(s) at offset {}",
                self.offset
            ))
        })?;
        if end > self.bytes.len() {
            return Err(ReplayError::MalformedStream(format!(
                "unexpected end of data: need {size} byte(s) at offset {}, only {} remain",
                self.offset,
                self.bytes.len() - self.offset
            )));
        }
        Ok(end)
    }

    pub(crate) fn read_bytes(&mut self, count: usize) -> Result<&'a [u8], ReplayError> {
        let end = self.require(count)?;
        let slice = &self.bytes[self.offset..end];
        self.offset = end;
        Ok(slice)
    }

    pub(crate) fn read_array<const N: usize>(&mut self) -> Result<[u8; N], ReplayError> {
        let slice = self.read_bytes(N)?;
        let mut arr = [0u8; N];
        arr.copy_from_slice(slice);
        Ok(arr)
    }

    pub(crate) fn read_u8(&mut self) -> Result<u8, ReplayError> {
        let [b] = self.read_array::<1>()?;
        Ok(b)
    }

    pub(crate) fn read_i8(&mut self) -> Result<i8, ReplayError> {
        let [b] = self.read_array::<1>()?;
        Ok(i8::from_le_bytes([b]))
    }

    pub(crate) fn read_u16(&mut self) -> Result<u16, ReplayError> {
        Ok(u16::from_le_bytes(self.read_array::<2>()?))
    }

    pub(crate) fn read_i32(&mut self) -> Result<i32, ReplayError> {
        Ok(i32::from_le_bytes(self.read_array::<4>()?))
    }

    pub(crate) fn read_u32(&mut self) -> Result<u32, ReplayError> {
        Ok(u32::from_le_bytes(self.read_array::<4>()?))
    }

    pub(crate) fn read_f32(&mut self) -> Result<f32, ReplayError> {
        Ok(f32::from_le_bytes(self.read_array::<4>()?))
    }

    pub(crate) fn read_u64(&mut self) -> Result<u64, ReplayError> {
        Ok(u64::from_le_bytes(self.read_array::<8>()?))
    }

    /// Reads a fixed-width, NUL-padded UTF-8 byte field, trimming at the first NUL
    /// (or reading the entire width if no NUL byte is present).
    pub(crate) fn read_fixed_string(&mut self, width: usize) -> Result<String, ReplayError> {
        let raw = self.read_bytes(width)?;
        let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        Ok(String::from_utf8_lossy(&raw[..end]).into_owned())
    }

    pub(crate) fn skip(&mut self, count: usize) -> Result<(), ReplayError> {
        let end = self.require(count)?;
        self.offset = end;
        Ok(())
    }
}

/// Little-endian binary buffer writer.
pub(crate) struct BinaryWriter {
    buf: Vec<u8>,
}

impl BinaryWriter {
    pub(crate) const fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            buf: Vec::with_capacity(capacity),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.buf.len()
    }

    pub(crate) fn into_vec(self) -> Vec<u8> {
        self.buf
    }

    pub(crate) fn write_u8(&mut self, value: u8) {
        self.buf.push(value);
    }

    pub(crate) fn write_i8(&mut self, value: i8) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn write_u16(&mut self, value: u16) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn write_i32(&mut self, value: i32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn write_u32(&mut self, value: u32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn write_f32(&mut self, value: f32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn write_u64(&mut self, value: u64) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub(crate) fn write_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub(crate) fn write_zeros(&mut self, count: usize) {
        self.buf.resize(self.buf.len() + count, 0);
    }

    /// Writes `s` as fixed-width UTF-8, NUL-padded to `width` bytes.
    ///
    /// If `s` exceeds `width` bytes, it is truncated at a UTF-8 character
    /// boundary so no multi-byte sequence is split.
    pub(crate) fn write_fixed_string(&mut self, s: &str, width: usize) {
        let bytes = s.as_bytes();
        let mut end = bytes.len().min(width);
        if end < bytes.len() {
            while end > 0 && (bytes[end] & 0xc0) == 0x80 {
                end -= 1;
            }
        }
        self.buf.extend_from_slice(&bytes[..end]);
        self.write_zeros(width - end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_primitives_at_extremes() {
        let mut w = BinaryWriter::new();
        w.write_u8(0);
        w.write_u8(u8::MAX);
        w.write_i8(i8::MIN);
        w.write_i8(i8::MAX);
        w.write_u16(0);
        w.write_u16(u16::MAX);
        w.write_i32(i32::MIN);
        w.write_i32(i32::MAX);
        w.write_u32(0);
        w.write_u32(u32::MAX);
        w.write_f32(1.5);
        w.write_f32(-0.25);
        w.write_u64(0);
        w.write_u64(u64::MAX);

        let bytes = w.into_vec();
        let mut r = BinaryReader::new(&bytes);
        assert_eq!(r.read_u8().unwrap(), 0);
        assert_eq!(r.read_u8().unwrap(), u8::MAX);
        assert_eq!(r.read_i8().unwrap(), i8::MIN);
        assert_eq!(r.read_i8().unwrap(), i8::MAX);
        assert_eq!(r.read_u16().unwrap(), 0);
        assert_eq!(r.read_u16().unwrap(), u16::MAX);
        assert_eq!(r.read_i32().unwrap(), i32::MIN);
        assert_eq!(r.read_i32().unwrap(), i32::MAX);
        assert_eq!(r.read_u32().unwrap(), 0);
        assert_eq!(r.read_u32().unwrap(), u32::MAX);
        assert_eq!(r.read_f32().unwrap(), 1.5);
        assert_eq!(r.read_f32().unwrap(), -0.25);
        assert_eq!(r.read_u64().unwrap(), 0);
        assert_eq!(r.read_u64().unwrap(), u64::MAX);
        assert!(!r.has_more());
    }

    #[test]
    fn writes_little_endian_byte_order() {
        let mut w = BinaryWriter::new();
        w.write_u16(0x1234);
        w.write_u32(0x89ab_cdef);
        let bytes = w.into_vec();
        assert_eq!(&bytes[..2], &[0x34, 0x12]);
        assert_eq!(&bytes[2..6], &[0xef, 0xcd, 0xab, 0x89]);
    }

    #[test]
    fn fixed_strings_truncate_on_utf8_char_boundaries() {
        let mut w = BinaryWriter::new();
        w.write_fixed_string("hi", 8);
        w.write_fixed_string("way too long", 4);
        w.write_fixed_string("abcd", 4);
        w.write_fixed_string("ジェイ", 7);
        w.write_fixed_string("Zoë!", 3);
        let bytes = w.into_vec();

        let mut r = BinaryReader::new(&bytes);
        assert_eq!(r.read_fixed_string(8).unwrap(), "hi");
        assert_eq!(r.read_fixed_string(4).unwrap(), "way ");
        assert_eq!(r.read_fixed_string(4).unwrap(), "abcd");
        assert_eq!(r.read_fixed_string(7).unwrap(), "ジェ");
        assert_eq!(r.read_fixed_string(3).unwrap(), "Zo");
        assert!(!r.has_more());
    }

    #[test]
    fn invalid_utf8_decodes_lossily_without_panicking() {
        let raw = [b'A', 0xff, 0xfe, b'B', 0, 0];
        let mut r = BinaryReader::new(&raw);
        let decoded = r.read_fixed_string(6).unwrap();
        assert_eq!(decoded, "A\u{fffd}\u{fffd}B");
    }

    #[test]
    fn reader_bounds_checks_never_panic() {
        let mut r = BinaryReader::new(&[1, 2, 3]);
        assert!(r.read_u32().is_err());
        assert!(r.skip(4).is_err());
        assert!(r.skip(usize::MAX).is_err());
        assert_eq!(r.len(), 3);
        assert_eq!(r.position(), 0);
    }
}
