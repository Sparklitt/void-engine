/// Elements an array may hold, so `⍳` or `⍴` of a large number is a typed error, not a host allocation.
pub const MAX_ELEMENTS: usize = 1 << 20;
