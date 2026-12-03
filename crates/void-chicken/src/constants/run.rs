/// A line of this many words or more pushes a number instead of running an opcode.
pub(crate) const PUSH_FROM: u8 = 10;

/// Opcode 3, `fox`: subtracts the top two values.
pub(crate) const FOX: u8 = 3;

/// Opcode 4, `rooster`: multiplies the top two values.
pub(crate) const ROOSTER: u8 = 4;

/// Opcode 5, `compare`: pushes whether the top two values are equal.
pub(crate) const COMPARE: u8 = 5;

/// Opcode 6, `pick`: pushes a value from the stack or the input register.
pub(crate) const PICK: u8 = 6;

/// Opcode 7, `peck`: stores the second value at the address on top.
pub(crate) const PECK: u8 = 7;

/// Opcode 8, `fr`: jumps by the second value if the top one is true.
pub(crate) const FR: u8 = 8;

/// Opcode 9, `BBQ`: pushes the character of the top value.
pub(crate) const BBQ: u8 = 9;

/// The last character code `BBQ` takes: past the Basic Multilingual Plane, JavaScript indexes a string by UTF-16
/// units and Python by code points.
pub(crate) const BBQ_MAX: u32 = 0xFFFF;

/// The C1 controls: HTML reads `&#128;` to `&#159;` as Windows-1252 characters, chickenpy writes the controls.
pub(crate) const C1: std::ops::RangeInclusive<u32> = 0x80..=0x9F;
