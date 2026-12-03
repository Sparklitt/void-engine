//! QR Codes written by another encoder, qrencode 4.1.1, from known text: every error correction level, numeric,
//! alphanumeric and byte segments, versions 1 to 40, then codes with modules flipped (within and past what their
//! error correction holds, built by a script from qrencode's own matrix). zbarimg 0.23.93 reads the same text from
//! each but the one-pixel version 40 and the ruined one. Then the refusals and the port's conformance suite.

use void_qr::Qr;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn read(png: &[u8]) -> Result<Vec<u8>, RunError> {
    Qr.run(png, b"", Budget::default()).map(|r| r.output)
}

macro_rules! samples {
    ($($test:ident: $file:literal => $text:expr),* $(,)?) => {$(
        #[test]
        fn $test() {
            let png = include_bytes!(concat!("samples/", $file, ".png"));
            assert_eq!(String::from_utf8_lossy(&read(png).unwrap()), $text);
        }
    )*};
}

samples! {
    numeric_level_l: "numeric-l" => "01234567890123456789",
    alphanumeric_level_m: "alnum-m" => "HELLO WORLD 2026: VOID.BRR $%*+-./",
    byte_utf8_level_q: "byte-q" => "Ünïcode → {\"site\":{}}",
    mixed_segments: "mixed-m" => "ABC123456789012345abcdef",
    version_7_level_h: "version7-h" => "version seven",
    version_15_two_pixel_modules: "version15-m" => "fifteen ".repeat(30),
    version_40_one_pixel_modules: "version40-l" => "x".repeat(2900),
    version_4_full: "long-l" => "y".repeat(78),
    clean_matrix: "clean-m" => "damaged but readable",
    damaged_modules_are_corrected: "damaged-m" => "damaged but readable",
}

/// E43: more damage than the error correction holds is refused, never guessed.
#[test]
fn ruined_code_is_refused() {
    let png = include_bytes!("samples/ruined-l.png");
    assert_eq!(
        read(png),
        Err(RunError::Program {
            kind: "uncorrectable",
            at: None
        })
    );
}

#[test]
fn what_is_no_seal_is_refused() {
    assert_eq!(
        read(b"not a png"),
        Err(RunError::Program {
            kind: "image",
            at: None
        })
    );
}

#[test]
fn the_port_holds() {
    // A reader always halts, so "looping" is a seal larger than the small budget's steps (version 40, 31 329
    // modules) and "flooding" one whose text outgrows its bytes (version 4, 78 bytes) within them.
    let png = include_bytes!("samples/version7-h.png");
    let tiny = Budget {
        steps: 10,
        output_bytes: 64,
    };
    assert!(matches!(Qr.run(png, b"", tiny), Err(RunError::StepBudget { .. })));
    let mute = Budget {
        steps: 1_000_000,
        output_bytes: 4,
    };
    assert!(matches!(Qr.run(png, b"", mute), Err(RunError::OutputBudget { .. })));
    let failures = conformance::check(
        &Qr,
        Programs {
            halts: (include_bytes!("samples/numeric-l.png"), b"", b"01234567890123456789"),
            loops: include_bytes!("samples/version40-l.png"),
            floods: include_bytes!("samples/long-l.png"),
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
