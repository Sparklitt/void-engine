//! E145, E146: money written as CLDR writes it. Every expected string is CLDR 48's (ICU 78.2's
//! `Intl.NumberFormat(locale, {style: "currency", currency})`), not this code's; the formats are our locales' data.

use void_ir::{Id, Money, MoneyFormat};

const NBSP: &str = "\u{a0}";

fn format<'a>(lang: &str, symbol: &'a str, exponent: u32) -> MoneyFormat<'a> {
    let (decimal, group, min_grouping, pattern) = match lang {
        "es" => (",", ".", 2, "#\u{a0}¤"),
        _ => (".", ",", 1, "¤#"),
    };
    MoneyFormat {
        exponent,
        decimal,
        group,
        group_size: 3,
        min_grouping,
        minus: "-",
        pattern,
        symbol,
    }
}

fn money(minor: i64, currency: &str) -> Money {
    Money {
        minor,
        currency: Id::new(currency).unwrap_or_else(|_| unreachable!("the tests pass valid ids")),
    }
}

/// E145: an amount in each locale's own way, grouped, with its symbol where the locale puts it.
#[test]
fn amounts_read_as_cldr_writes_them() {
    let cases: [(&str, &str, &str, u32, i64, String); 9] = [
        ("en", "eur", "€", 2, 2_586_980, "€25,869.80".into()),
        ("es", "eur", "€", 2, 2_586_980, format!("25.869,80{NBSP}€")),
        ("ja", "jpy", "￥", 0, 25_870, "￥25,870".into()),
        ("ja", "eur", "€", 2, 2_586_980, "€25,869.80".into()),
        ("en", "jpy", "¥", 0, 25_870, "¥25,870".into()),
        ("es", "jpy", "JPY", 0, 25_870, format!("25.870{NBSP}JPY")),
        ("en", "eur", "€", 2, 5, "€0.05".into()),
        // CLDR's minimumGroupingDigits is 2 in es: four whole digits stay ungrouped.
        ("es", "eur", "€", 2, 123_450, format!("1234,50{NBSP}€")),
        ("en", "usd", "$", 2, 123_456_750, "$1,234,567.50".into()),
    ];
    for (lang, currency, symbol, exponent, minor, want) in cases {
        let got = money(minor, currency).write(&format(lang, symbol, exponent));
        assert_eq!(got, want, "{lang} {currency} {minor}");
    }
}

/// E146: zero and negative amounts: zero keeps its minor digits, a negative amount takes the minus before the whole
/// pattern.
#[test]
fn zero_and_negative_amounts() {
    let cases: [(&str, &str, &str, u32, i64, String); 7] = [
        ("en", "eur", "€", 2, 0, "€0.00".into()),
        ("es", "eur", "€", 2, 0, format!("0,00{NBSP}€")),
        ("ja", "jpy", "￥", 0, 0, "￥0".into()),
        ("en", "eur", "€", 2, -2_586_980, "-€25,869.80".into()),
        ("es", "eur", "€", 2, -2_586_980, format!("-25.869,80{NBSP}€")),
        ("ja", "jpy", "￥", 0, -25_870, "-￥25,870".into()),
        ("es", "usd", "US$", 2, -123_456_750, format!("-1.234.567,50{NBSP}US$")),
    ];
    for (lang, currency, symbol, exponent, minor, want) in cases {
        let got = money(minor, currency).write(&format(lang, symbol, exponent));
        assert_eq!(got, want, "{lang} {currency} {minor}");
    }
}

/// The extremes of an `i64` are written without overflow.
#[test]
fn the_largest_amounts() {
    let got = money(i64::MIN, "eur").write(&format("en", "€", 2));
    assert_eq!(got, "-€92,233,720,368,547,758.08");
}
