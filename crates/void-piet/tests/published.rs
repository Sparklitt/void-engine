//! Piet programs from the language's sample gallery (<https://www.dangermouse.net/esoteric/piet/samples.html>):
//! "Hello world" by David Morgan-Mar, Chad Etzel's alphabet, Thomas Schoch's "Artistic Hello World", Thomas
//! Polasek's factorials and François Tavin's power function, with the output the gallery states and npiet prints.
//! (The factorial sample holds a colour outside the twenty: it is the refusal's published case.)
//! Then small images built here for the refusals and the port's conformance suite.

use void_piet::Piet;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &[u8], input: &str) -> Result<Vec<u8>, RunError> {
    Piet.run(program, input.as_bytes(), Budget::default()).map(|r| r.output)
}

#[test]
fn hello_world() {
    assert_eq!(
        run(include_bytes!("samples/Piet_hello.png"), "").unwrap(),
        b"Hello world!"
    );
}

#[test]
fn the_alphabet() {
    assert_eq!(
        run(include_bytes!("samples/alpha_filled.png"), "").unwrap(),
        b"abcdefghijklmnopqrstuvwxyz"
    );
}

#[test]
fn artistic_hello_world_from_a_palette_image() {
    assert_eq!(run(include_bytes!("samples/hw6.png"), "").unwrap(), b"Hello, world!\n");
}

/// E38: the factorial sample paints ten codels (249, 20, 3), no Piet colour; npiet reads them as white, we refuse.
#[test]
fn a_colour_outside_the_twenty_is_refused() {
    assert_eq!(
        run(include_bytes!("samples/piet_factorial.png"), "5\n"),
        Err(RunError::Program {
            kind: "unknown-colour",
            at: Some(32)
        })
    );
}

#[test]
fn power_reads_two_numbers() {
    assert_eq!(run(include_bytes!("samples/power2.png"), "2\n10\n").unwrap(), b"1024");
}

/// One row of codels, as a PNG.
#[expect(clippy::unwrap_used, reason = "a test helper encoding a few codels into memory")]
fn row(colours: &[[u8; 3]]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, u32::try_from(colours.len()).unwrap(), 1);
    enc.set_color(png::ColorType::Rgb);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(&colours.concat()).unwrap();
    w.finish().unwrap();
    out
}

const RED: [u8; 3] = [0xFF, 0x00, 0x00];
const LIGHT_RED: [u8; 3] = [0xFF, 0xC0, 0xC0];
const DARK_RED: [u8; 3] = [0xC0, 0x00, 0x00];
const LIGHT_YELLOW: [u8; 3] = [0xFF, 0xFF, 0xC0];
const YELLOW: [u8; 3] = [0xFF, 0xFF, 0x00];
const CYAN: [u8; 3] = [0x00, 0xFF, 0xFF];
const LIGHT_MAGENTA: [u8; 3] = [0xFF, 0xC0, 0xFF];

/// E38: what the specification leaves open is refused.
#[test]
fn what_the_specification_leaves_open_is_refused() {
    assert_eq!(
        run(&row(&[RED, [0x12, 0x34, 0x56]]), ""),
        Err(RunError::Program {
            kind: "unknown-colour",
            at: Some(1)
        })
    );
    // push 1, push 2, subtract (-1), push 1, divide: -1 / 1 rounds one way or the other.
    let divide = row(&[LIGHT_RED, RED, RED, DARK_RED, LIGHT_YELLOW, YELLOW, CYAN]);
    assert_eq!(
        run(&divide, ""),
        Err(RunError::Program {
            kind: "division-sign",
            at: None
        })
    );
}

#[test]
fn the_port_conformance_suite_passes() {
    let hello = include_bytes!("samples/Piet_hello.png");
    // Red and light red: pop one way, push the other, for ever.
    let loops = row(&[RED, LIGHT_RED]);
    // push 1, out(number) going right; multiply and pop (both ignored) coming back; again.
    let floods = row(&[RED, DARK_RED, LIGHT_MAGENTA]);
    let programs = Programs {
        halts: (hello, b"", b"Hello world!"),
        loops: &loops,
        floods: &floods,
    };
    assert_eq!(conformance::check(&Piet, programs), vec![]);
}
