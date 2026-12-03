/// The widest row a program may ask for: far above any texture, small enough that a row is cheap.
pub const MAX_WIDTH: usize = 65_536;

/// The number of rules: one bit per three-cell neighbourhood.
pub(crate) const RULES: u32 = 256;

/// The keys a program sets, in the order `Program::read` unpacks them.
pub(crate) const KEYS: [&str; 5] = ["rule", "width", "generations", "seed", "prefix"];
