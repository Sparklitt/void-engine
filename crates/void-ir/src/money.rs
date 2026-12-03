//! Money as a message argument: an integer amount in a currency's minor unit, written in a locale's
//! way (a locale's money format, taken from CLDR) without a float or a sum: the backend computes, we show.

use serde::{Deserialize, Serialize};

use crate::Id;

/// An amount in a currency's minor unit (cents for `eur`): never a float, never computed here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Money {
    /// The amount in minor units.
    pub minor: i64,
    /// The currency, its ISO 4217 code in lowercase.
    pub currency: Id,
}

/// How a locale writes an amount in one currency, CLDR's currency format spelled out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoneyFormat<'a> {
    /// Digits after the decimal mark: the currency's ISO 4217 exponent (`eur` 2, `jpy` 0).
    pub exponent: u32,
    /// The decimal mark.
    pub decimal: &'a str,
    /// The grouping separator.
    pub group: &'a str,
    /// Digits per group.
    pub group_size: u32,
    /// Groups are written only when the whole part has at least `group_size + min_grouping` digits (CLDR's
    /// minimumGroupingDigits: es writes `1234,50` but `25.869,80`).
    pub min_grouping: u32,
    /// The sign before a negative amount, before the whole pattern.
    pub minus: &'a str,
    /// Where the number (`#`) and the symbol (`¤`) go, and what is between them.
    pub pattern: &'a str,
    /// The currency's symbol in the locale.
    pub symbol: &'a str,
}

/// The number placeholder of [`MoneyFormat::pattern`].
pub const NUMBER: &str = "#";
/// The symbol placeholder of [`MoneyFormat::pattern`] (CLDR's).
pub const SYMBOL: &str = "¤";

impl Money {
    /// The amount as `format` writes it: 2586980 in `eur` is `€25,869.80` in en and `25.869,80 €` in es.
    #[must_use]
    pub fn write(&self, format: &MoneyFormat) -> String {
        let digits = self.minor.unsigned_abs().to_string();
        let places = usize::try_from(format.exponent).unwrap_or(usize::MAX);
        let padded = format!("{digits:0>width$}", width = places.saturating_add(1));
        let (whole, minor) = padded.split_at(padded.len() - places);
        let mut number = grouped(whole, format);
        if places > 0 {
            number.push_str(format.decimal);
            number.push_str(minor);
        }
        let shown = format
            .pattern
            .replace(SYMBOL, format.symbol)
            .replacen(NUMBER, &number, 1);
        if self.minor < 0 {
            format!("{}{shown}", format.minus)
        } else {
            shown
        }
    }
}

/// `whole` with a separator every `group_size` digits from the right, when it is long enough to group.
fn grouped(whole: &str, format: &MoneyFormat) -> String {
    let size = usize::try_from(format.group_size).unwrap_or(usize::MAX);
    let least = usize::try_from(format.min_grouping).unwrap_or(usize::MAX);
    if size == 0 || whole.len() < size.saturating_add(least) {
        return whole.to_owned();
    }
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(size) {
            out.push_str(format.group);
        }
        out.push(c);
    }
    out
}
