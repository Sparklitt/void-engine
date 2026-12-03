pub(crate) mod carrier;

/// Bytes of the header after the magic: version, length (u32), checksum (u32), all big-endian.
pub(crate) const HEADER: usize = 1 + 4 + 4;

/// The reflected polynomial of CRC-32 (IEEE 802.3), as PNG and zlib use it.
pub(crate) const CRC_POLY: u32 = 0xEDB8_8320;
