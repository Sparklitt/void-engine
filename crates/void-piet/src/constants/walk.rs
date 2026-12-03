//! The specification's command table.

/// Attempts to leave a block before the program ends: each DP with each CC.
pub(crate) const ATTEMPTS: u32 = 8;
/// The commands by their steps along the hue and lightness cycles (the specification's table).
pub(crate) type Command = (usize, usize);
/// `push`: 0 hue steps, 1 lightness step.
pub(crate) const PUSH: Command = (0, 1);
/// `pop`: 0 hue steps, 2 lightness steps.
pub(crate) const POP: Command = (0, 2);
/// `add`: 1 hue step, 0 lightness steps.
pub(crate) const ADD: Command = (1, 0);
/// `subtract`: 1 hue step, 1 lightness step.
pub(crate) const SUBTRACT: Command = (1, 1);
/// `multiply`: 1 hue step, 2 lightness steps.
pub(crate) const MULTIPLY: Command = (1, 2);
/// `divide`: 2 hue steps, 0 lightness steps.
pub(crate) const DIVIDE: Command = (2, 0);
/// `mod`: 2 hue steps, 1 lightness step.
pub(crate) const MOD: Command = (2, 1);
/// `not`: 2 hue steps, 2 lightness steps.
pub(crate) const NOT: Command = (2, 2);
/// `greater`: 3 hue steps, 0 lightness steps.
pub(crate) const GREATER: Command = (3, 0);
/// `pointer`: 3 hue steps, 1 lightness step.
pub(crate) const POINTER: Command = (3, 1);
/// `switch`: 3 hue steps, 2 lightness steps.
pub(crate) const SWITCH: Command = (3, 2);
/// `duplicate`: 4 hue steps, 0 lightness steps.
pub(crate) const DUPLICATE: Command = (4, 0);
/// `roll`: 4 hue steps, 1 lightness step.
pub(crate) const ROLL: Command = (4, 1);
/// `in(number)`: 4 hue steps, 2 lightness steps.
pub(crate) const IN_NUMBER: Command = (4, 2);
/// `in(char)`: 5 hue steps, 0 lightness steps.
pub(crate) const IN_CHAR: Command = (5, 0);
/// `out(number)`: 5 hue steps, 1 lightness step.
pub(crate) const OUT_NUMBER: Command = (5, 1);
/// `out(char)`: 5 hue steps, 2 lightness steps.
pub(crate) const OUT_CHAR: Command = (5, 2);
/// The number base of `in(number)` and `out(number)`.
pub(crate) const RADIX: u32 = 10;
