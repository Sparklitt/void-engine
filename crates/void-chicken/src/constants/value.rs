/// The largest integer JavaScript holds exactly (`Number.MAX_SAFE_INTEGER`, 2^53 - 1): past it the original rounds
/// and chickenpy does not, so a result beyond it is refused.
pub(crate) const MAX_SAFE: i64 = 9_007_199_254_740_991;
