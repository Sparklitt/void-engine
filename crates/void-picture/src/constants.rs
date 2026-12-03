//! The sizes a picture is drawn with, in pixels.

/// A picture is this wide: a phone's width, so a page reads as a tall strip.
pub const PICTURE_WIDTH: u64 = 480;

/// The space between a box's outline and what it holds, and around the whole page.
pub const PICTURE_PADDING: u64 = 8;

/// A box's outline is this thick.
pub const PICTURE_BORDER: u64 = 2;

/// The space between two things stacked in one box.
pub const PICTURE_GAP: u64 = 6;

/// A line of text is this tall; its bar fills [`PICTURE_BAR`] of it, the rest is the space to the next line.
pub const PICTURE_LINE: u64 = 8;

/// The height of a text's bar within its line.
pub const PICTURE_BAR: u64 = 4;

/// Each character of a text is a bar this wide: the picture shows how long a text is, not its letters.
pub const PICTURE_ADVANCE: u64 = 4;

/// A picture taller than this is refused (E142): it keeps a runaway page from writing a huge file.
pub const PICTURE_MAX_SIDE: u64 = 8192;
