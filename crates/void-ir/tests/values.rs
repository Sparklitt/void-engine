//! Ids, ratios and colours accept their one spelling and refuse the rest (E28, E29).

use void_ir::{Id, IdError, Ratio, RatioError, Rgb, RgbError};

#[test]
fn ids() {
    let cases: [(&str, Result<(), IdError>); 7] = [
        ("hero", Ok(())),
        ("color-accent-2", Ok(())),
        ("", Err(IdError::Empty)),
        ("Hero", Err(IdError::BadByte { at: 0 })),
        ("2col", Err(IdError::BadByte { at: 0 })),
        ("hero cta", Err(IdError::BadByte { at: 4 })),
        ("héro", Err(IdError::BadByte { at: 1 })),
    ];
    for (input, expected) in cases {
        assert_eq!(Id::new(input).map(|_| ()), expected, "{input:?}");
    }
}

/// A ratio's parts, or why it was refused.
type Parsed = Result<(u32, u32), RatioError>;

#[test]
fn ratios() {
    let cases: [(&str, Parsed); 10] = [
        ("5/4", Ok((5, 4))),
        ("1/1", Ok((1, 1))),
        ("4294967295/1", Ok((u32::MAX, 1))),
        ("10/8", Err(RatioError::NotReduced)),
        ("0/4", Err(RatioError::Shape)),
        ("5/0", Err(RatioError::Shape)),
        ("4294967296/1", Err(RatioError::Range)),
        ("1.25", Err(RatioError::Shape)),
        ("-5/4", Err(RatioError::Shape)),
        ("05/4", Err(RatioError::Shape)),
    ];
    for (input, expected) in cases {
        assert_eq!(Ratio::parse(input).map(|r| (r.num(), r.den())), expected, "{input:?}");
    }
    assert_eq!(Ratio::new(0, 1), Err(RatioError::Range));
    assert_eq!(String::from(Ratio::new(5, 4).expect("5/4")), "5/4");
}

#[test]
fn colours() {
    assert_eq!(Rgb::parse("#d24bff"), Ok(Rgb([0xd2, 0x4b, 0xff])));
    assert_eq!(String::from(Rgb([0, 0x0a, 0xff])), "#000aff");
    for bad in ["d24bff", "#D24BFF", "#d24bf", "#d24bff0", "#g24bff", "#+d24bf"] {
        assert_eq!(Rgb::parse(bad), Err(RgbError::Shape), "{bad:?}");
    }
}
