/// The words of memory: ten trits.
pub(crate) const WORDS: usize = 59049;

/// The largest word, ten trits of 2: what `/` reads at the end of the input.
pub(crate) const ALL_TWOS: u16 = 59048;

/// The printable characters a word must be to run or be enciphered: `!` to `~`, 94 of them.
pub(crate) const FIRST: u16 = 33;

/// The last printable character, `~`.
pub(crate) const LAST: u16 = 126;

/// How many printable characters there are, `!` to `~`.
pub(crate) const CHARACTERS: usize = 94;

/// A trit's values, and those of a pair of trits.
pub(crate) const TRIT: u16 = 3;

/// The values of a pair of trits.
pub(crate) const PAIR: u16 = 9;

/// A trit's weight in the top place: rotating right moves the lowest trit there.
pub(crate) const TOP_TRIT: u16 = 19683;

/// The crazy operation on two trits at a time (`malbolge.c`'s `o`): row from `[D]`, column from `A`.
pub(crate) const CRAZY: [[u16; 9]; 9] = [
    [4, 3, 3, 1, 0, 0, 1, 0, 0],
    [4, 3, 5, 1, 0, 2, 1, 0, 2],
    [5, 5, 4, 2, 2, 1, 2, 2, 1],
    [4, 3, 3, 1, 0, 0, 7, 6, 6],
    [4, 3, 5, 1, 0, 2, 7, 6, 8],
    [5, 5, 4, 2, 2, 1, 8, 8, 7],
    [7, 6, 6, 7, 6, 6, 4, 3, 3],
    [7, 6, 8, 7, 6, 8, 4, 3, 5],
    [8, 8, 7, 8, 8, 7, 5, 5, 4],
];

/// The weights of the five pairs of trits in a word.
pub(crate) const PAIRS: [u16; 5] = [1, 9, 81, 729, 6561];
