/// Units inside a group of four digits, by position: none, ten, hundred, thousand.
pub(crate) const SMALL: [(char, i64); 3] = [('十', 10), ('百', 100), ('千', 1000)];

/// Units of each group of four digits: 10^4, 10^8, 10^12, 10^16.
pub(crate) const LARGE: [(char, i64); 4] = [
    ('萬', 10_000),
    ('億', 100_000_000),
    ('兆', 1_000_000_000_000),
    ('京', 10_000_000_000_000_000),
];

/// Digits in one group, the step between large units.
pub(crate) const GROUP: u32 = 4;
