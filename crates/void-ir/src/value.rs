//! The checked values of the IR: ids, exact ratios and colours. Each refuses a bad spelling with a typed error that
//! names the position, never the input (it may come from any stage).

use crate::constants::value::{CHANNELS, HEX};
use std::fmt;
use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

/// A stage, page, message, token, theme or icon id: a lowercase ASCII letter, then lowercase letters, digits or
/// hyphens (see [`Id::new`]).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Id(String);

/// Why a string is not an [`Id`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdError {
    /// The string is empty.
    Empty,
    /// The byte at this offset is not allowed there.
    BadByte {
        /// Byte offset of the first offending byte.
        at: usize,
    },
}

impl Id {
    /// The id spelled by `s`, or why it is not one.
    ///
    /// # Errors
    /// [`IdError`] when `s` is empty or has a byte an id may not have at that place.
    pub fn new(s: &str) -> Result<Self, IdError> {
        let first = s.bytes().next().ok_or(IdError::Empty)?;
        if !first.is_ascii_lowercase() {
            return Err(IdError::BadByte { at: 0 });
        }
        if let Some(at) = s
            .bytes()
            .position(|b| !(b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
        {
            return Err(IdError::BadByte { at });
        }
        Ok(Self(s.to_owned()))
    }

    /// The id as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Id {
    type Error = IdError;
    fn try_from(s: String) -> Result<Self, IdError> {
        Self::new(&s)
    }
}

impl From<Id> for String {
    fn from(id: Id) -> Self {
        id.0
    }
}

/// An exact positive fraction in lowest terms, written `"5/4"`. One value has one spelling, so
/// `"10/8"` is refused rather than reduced.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Ratio {
    num: NonZeroU32,
    den: NonZeroU32,
}

/// Why a string is not a [`Ratio`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatioError {
    /// Not `<digits>/<digits>`, both without a leading zero.
    Shape,
    /// A part is zero or does not fit in 32 bits.
    Range,
    /// The fraction can be reduced; write it in lowest terms.
    NotReduced,
}

impl Ratio {
    /// The fraction `num/den`, or why it is not one we accept.
    ///
    /// # Errors
    /// [`RatioError::Range`] for a zero part, [`RatioError::NotReduced`] when the parts share a factor.
    pub fn new(num: u32, den: u32) -> Result<Self, RatioError> {
        let (Some(n), Some(d)) = (NonZeroU32::new(num), NonZeroU32::new(den)) else {
            return Err(RatioError::Range);
        };
        if gcd(num, den) != 1 {
            return Err(RatioError::NotReduced);
        }
        Ok(Self { num: n, den: d })
    }

    /// The fraction spelled `s` (`"5/4"`).
    ///
    /// # Errors
    /// [`RatioError`] for any other shape, a zero or oversized part, or a fraction not in lowest terms.
    pub fn parse(s: &str) -> Result<Self, RatioError> {
        let (n, d) = s.split_once('/').ok_or(RatioError::Shape)?;
        Self::new(part(n)?, part(d)?)
    }

    /// The numerator.
    #[must_use]
    pub fn num(self) -> u32 {
        self.num.get()
    }

    /// The denominator.
    #[must_use]
    pub fn den(self) -> u32 {
        self.den.get()
    }
}

fn part(s: &str) -> Result<u32, RatioError> {
    if s.is_empty() || s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(RatioError::Shape);
    }
    s.parse().map_err(|_| RatioError::Range)
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl TryFrom<String> for Ratio {
    type Error = RatioError;
    fn try_from(s: String) -> Result<Self, RatioError> {
        Self::parse(&s)
    }
}

impl From<Ratio> for String {
    fn from(r: Ratio) -> Self {
        format!("{}/{}", r.num, r.den)
    }
}

/// Hex digits per channel in `#rrggbb`.
const DIGITS_PER_CHANNEL: usize = 2;

/// A colour, written `"#rrggbb"` in lowercase hex (the theme schema's spelling).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Rgb(pub [u8; CHANNELS]);

/// Why a string is not an [`Rgb`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RgbError {
    /// Not `#` and six lowercase hex digits.
    Shape,
}

impl Rgb {
    /// The colour spelled `s` (`"#d24bff"`).
    ///
    /// # Errors
    /// [`RgbError::Shape`] for anything but `#` and six lowercase hex digits.
    pub fn parse(s: &str) -> Result<Self, RgbError> {
        let hex = s.strip_prefix('#').ok_or(RgbError::Shape)?;
        let lower_hex = |b: u8| b.is_ascii_digit() || (b.is_ascii_hexdigit() && b.is_ascii_lowercase());
        if hex.len() != CHANNELS * DIGITS_PER_CHANNEL || !hex.bytes().all(lower_hex) {
            return Err(RgbError::Shape);
        }
        let mut rgb = [0; CHANNELS];
        for (i, channel) in rgb.iter_mut().enumerate() {
            let digits = &hex[i * DIGITS_PER_CHANNEL..(i + 1) * DIGITS_PER_CHANNEL];
            *channel = u8::from_str_radix(digits, HEX).map_err(|_| RgbError::Shape)?;
        }
        Ok(Self(rgb))
    }
}

impl TryFrom<String> for Rgb {
    type Error = RgbError;
    fn try_from(s: String) -> Result<Self, RgbError> {
        Self::parse(&s)
    }
}

impl From<Rgb> for String {
    fn from(Rgb([r, g, b]): Rgb) -> Self {
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

/// Errors read as their variant (`BadByte { at: 4 }`): typed, with positions only, never the input. The words a
/// person reads come from messages.
macro_rules! display_as_debug {
    ($($t:ty),*) => {$(
        impl fmt::Display for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(self, f)
            }
        }
    )*};
}
display_as_debug!(IdError, RatioError, RgbError);
