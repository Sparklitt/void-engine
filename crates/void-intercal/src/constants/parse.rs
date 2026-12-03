/// The labels C-INTERCAL accepts on a statement: 1 to 65535 (E197).
pub(crate) const LABEL_MAX: u64 = 0xffff;

/// The label ranges C-INTERCAL fills from its system and floating-point libraries when a program uses one without
/// defining any; this interpreter has neither, so it refuses.
pub(crate) const LIBRARIES: [std::ops::RangeInclusive<u64>; 2] = [1000..=1999, 5000..=5999];

/// Fewer than one `PLEASE` in this many statements (less one) is insufficiently polite (E079).
pub(crate) const RUDE_RATIO: usize = 5;

/// One in fewer than this many is overly polite (E099).
pub(crate) const FAWNING_RATIO: usize = 3;
