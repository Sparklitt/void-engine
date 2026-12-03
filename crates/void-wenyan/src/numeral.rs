//! Chinese numerals as Wenyan writes and prints them: `一百零七`, `負五`. Printing follows `@wenyan/cli`'s default
//! output: every digit carries its unit (`一十二`), one `零` stands for a run of zeros before a digit.

use crate::constants::numeral::{GROUP, LARGE, SMALL};

/// The sign of a negative number.
const MINUS: char = '負';
const ZERO: char = '零';
/// The digits one to nine, at their value's index.
const DIGITS: [char; 10] = [ZERO, '一', '二', '三', '四', '五', '六', '七', '八', '九'];

/// Whether `c` may appear in a numeral.
pub fn is_numeral(c: char) -> bool {
    c == MINUS
        || c == '〇'
        || DIGITS.contains(&c)
        || SMALL.iter().any(|(u, _)| *u == c)
        || LARGE.iter().any(|(u, _)| *u == c)
}

fn digit(c: char) -> Option<i64> {
    if c == '〇' {
        return Some(0);
    }
    DIGITS.iter().position(|d| *d == c).and_then(|i| i64::try_from(i).ok())
}

/// The value of a numeral, or `None` when it is malformed (two digits in a row) or overflows.
pub fn parse(text: &str) -> Option<i64> {
    let (negative, body) = match text.strip_prefix(MINUS) {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (mut total, mut section, mut pending): (i64, i64, Option<i64>) = (0, 0, None);
    if body.is_empty() {
        return None;
    }
    for c in body.chars() {
        if let Some(d) = digit(c) {
            if pending.is_some_and(|p| p != 0) {
                return None;
            }
            pending = Some(d);
        } else if let Some((_, u)) = SMALL.iter().find(|(s, _)| *s == c) {
            section = section.checked_add(pending.unwrap_or(1).checked_mul(*u)?)?;
            pending = None;
        } else {
            let (_, u) = LARGE.iter().find(|(l, _)| *l == c)?;
            section = section.checked_add(pending.unwrap_or(0))?;
            total = total.checked_add(section.checked_mul(*u)?)?;
            (section, pending) = (0, None);
        }
    }
    total = total.checked_add(section.checked_add(pending.unwrap_or(0))?)?;
    Some(if negative { total.checked_neg()? } else { total })
}

/// `n` written as `@wenyan/cli` prints it.
pub fn format(n: i64) -> String {
    let mut out = String::new();
    if n < 0 {
        out.push(MINUS);
    }
    let digits: Vec<i64> = n
        .unsigned_abs()
        .to_string()
        .bytes()
        .map(|b| i64::from(b - b'0'))
        .collect();
    if digits == [0] {
        out.push(ZERO);
        return out;
    }
    let (mut started, mut zero_run) = (false, false);
    let mut group_has_digit = false;
    for (i, d) in digits.iter().enumerate() {
        let place = u32::try_from(digits.len() - 1 - i).unwrap_or(0);
        if *d == 0 {
            zero_run = started;
        } else {
            if zero_run {
                out.push(ZERO);
                zero_run = false;
            }
            out.push(DIGITS[usize::try_from(*d).unwrap_or(0)]);
            if let Some(i) = (place % GROUP).checked_sub(1) {
                out.push(SMALL[i as usize].0);
            }
            (started, group_has_digit) = (true, true);
        }
        if place % GROUP == 0 && place > 0 {
            if group_has_digit {
                out.push(LARGE[(place / GROUP - 1) as usize].0);
            }
            group_has_digit = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{format, parse};

    /// Rows from `@wenyan/cli` 0.3.4 printing each numeral (`書之`).
    const PRINTED: [(i64, &str); 16] = [
        (0, "零"),
        (10, "一十"),
        (12, "一十二"),
        (101, "一百零一"),
        (110, "一百一十"),
        (1001, "一千零一"),
        (1010, "一千零一十"),
        (10_000, "一萬"),
        (10_001, "一萬零一"),
        (100_100, "一十萬零一百"),
        (1_000_000, "一百萬"),
        (12_345_678, "一千二百三十四萬五千六百七十八"),
        (100_000_000, "一億"),
        (100_010_000, "一億零一萬"),
        (200_003, "二十萬零三"),
        (-5, "負五"),
    ];

    #[test]
    fn prints_as_the_reference_cli() {
        for (n, text) in PRINTED {
            assert_eq!(format(n), text, "{n}");
            assert_eq!(parse(text), Some(n), "{n}");
        }
    }

    #[test]
    fn reads_the_short_forms() {
        assert_eq!(parse("十"), Some(10));
        assert_eq!(parse("十二"), Some(12));
        assert_eq!(parse("一千零七十一"), Some(1071));
        assert_eq!(parse("〇"), Some(0));
    }

    #[test]
    fn refuses_malformed_and_overflowing_numerals() {
        assert_eq!(parse("一二"), None);
        assert_eq!(parse("負"), None);
        assert_eq!(parse("九千京"), None);
        assert_eq!(format(i64::MIN).chars().next(), Some('負'));
    }
}
