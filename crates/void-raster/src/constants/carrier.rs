/// A JPEG file's first marker, start of image (SOI).
pub(crate) const JPEG_SOI: [u8; 2] = [0xFF, 0xD8];

/// The JPEG application segment (APP11) a payload box rides in.
pub(crate) const JPEG_APP11: u8 = 0xEB;

/// Markers after which entropy-coded data follows (SOS) or the image ends (EOI): the search stops there.
pub(crate) const JPEG_SOS: u8 = 0xDA;

/// The JPEG end of image marker (EOI).
pub(crate) const JPEG_EOI: u8 = 0xD9;
