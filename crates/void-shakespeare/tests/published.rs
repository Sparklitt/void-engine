//! Shakespeare plays published with shakespearelang 1.0.0 (MIT; `tests/sample_plays/` of its package), with the
//! input and output its own `test_sample_plays.py` gives each. Then the refusals and the port's conformance suite.

use void_shakespeare::Shakespeare;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str, input: &str) -> Result<String, RunError> {
    Shakespeare
        .run(program.as_bytes(), input.as_bytes(), Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn kind(program: &str) -> Option<&'static str> {
    match run(program, "") {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

macro_rules! published {
    ($($test:ident: $name:literal, $input:literal => $output:expr),* $(,)?) => {$(
        #[test]
        fn $test() {
            let program = include_str!(concat!("samples/", $name, ".spl"));
            assert_eq!(run(program, $input).unwrap(), $output);
        }
    )*};
}

const SIERPINSKI: &str = concat!(
    ">               *               \n",
    "              * *              \n",
    "             *   *             \n",
    "            * * * *            \n",
    "           *       *           \n",
    "          * *     * *          \n",
    "         *   *   *   *         \n",
    "        * * * * * * * *        \n",
    "       *               *       \n",
    "      * *             * *      \n",
    "     *   *           *   *     \n",
    "    * * * *         * * * *    \n",
    "   *       *       *       *   \n",
    "  * *     * *     * *     * *  \n",
    " *   *   *   *   *   *   *   * \n",
    "* * * * * * * * * * * * * * * *\n",
);

published! {
    hi: "hi", "" => "HI\n",
    hello_world: "hello_world", "" => "Hello World!\n",
    catch: "catch", "" => "CATCH",
    echo: "echo", "m123cfoobar123" => "m123c",
    primes: "primes", "20" => ">2\n3\n5\n7\n11\n13\n17\n19\n",
    reverse: "reverse", "first\nsecond\nthird" => "driht\ndnoces\ntsrif",
    sierpinski: "sierpinski", "4" => SIERPINSKI,
    parse_everything: "parse_everything", "45c" => "72H",
}

const CAST: &str = "A test. Romeo, a man. Juliet, a woman. Hamlet, a prince. Act I: One. Scene I: Two.\n";

fn play(lines: &str) -> String {
    format!("{CAST}{lines}")
}

#[test]
fn what_the_reference_refuses_is_refused() {
    for (lines, want) in [
        ("[Enter Romeo]\nRomeo: Open your heart!", "talking-to-nobody"),
        (
            "[Enter Romeo, Juliet and Hamlet]\nRomeo: Open your heart!",
            "ambiguous-you",
        ),
        ("[Enter Romeo and Juliet]\nHamlet: Open your heart!", "not-on-stage"),
        ("[Enter Romeo and Macbeth]", "not-initialized"),
        ("[Enter Romeo and Juliet]\n[Enter Romeo]", "already-on-stage"),
        ("[Enter Romeo and Juliet]\nRomeo: Recall thy past!", "empty-stack"),
        (
            "[Enter Romeo and Juliet]\nRomeo: You are the quotient between a cat and nothing!",
            "division-by-zero",
        ),
        (
            "[Enter Romeo and Juliet]\nRomeo: You are the square root of a pig!",
            "negative-root",
        ),
        (
            "[Enter Romeo and Juliet]\nRomeo: You are the factorial of a pig!",
            "negative-factorial",
        ),
        (
            "[Enter Romeo and Juliet]\nRomeo: You are a pig! Speak your mind!",
            "invalid-character",
        ),
        (
            "[Enter Romeo and Juliet]\nRomeo: Let us return to scene IX.",
            "no-such-scene",
        ),
        ("[Enter Romeo and Juliet]\nRomeo: Listen to your heart!", "end-of-input"),
        ("Romeo: Thou art a cat cat!", "parse"),
    ] {
        assert_eq!(kind(&play(lines)), Some(want), "{lines}");
    }
}

/// Past 2^53 the reference's floating-point quotient is not the exact one (refused, never guessed).
#[test]
fn integers_follow_the_reference_or_are_refused() {
    let big = "the factorial of the sum of a big big big big cat and a big big cat";
    let lines = format!("[Enter Romeo and Juliet]\nRomeo: You are the quotient between {big} and a cat!");
    assert_eq!(kind(&play(&lines)), Some("inexact"));
    let lines = "[Enter Romeo and Juliet]\nRomeo: You are the factorial of the square of a big big big cat!";
    assert_eq!(kind(&play(lines)), Some("overflow"));
    let lines = "[Enter Romeo and Juliet]\nRomeo: You are the quotient between a pig and the sum of a cat and a cat! \
                 Open your heart! You are the remainder of the quotient between a big big pig and a big cat! Open your heart!";
    assert_eq!(run(&play(lines), "").unwrap(), "00");
}

/// A jump to the sentence that jumps moves on, as the reference's `step_forward` does when the position is unchanged.
#[test]
fn a_jump_to_itself_moves_on() {
    let lines = "[Enter Romeo and Juliet]\nScene II: Again.\nRomeo: Let us return to scene II. Open your heart!";
    assert_eq!(run(&play(lines), "").unwrap(), "0");
}

#[test]
fn the_port_holds() {
    let halts = play("[Enter Romeo and Juliet]\nRomeo: You are a big big big big big cat! Open your heart!");
    let loops = play(
        "[Enter Romeo and Juliet]\nScene II: Again.\nRomeo: Are you as good as nothing? Let us return to scene II.",
    );
    let floods = play("[Enter Romeo and Juliet]\nScene II: Again.\nRomeo: Open your heart! Let us return to scene II.");
    let failures = conformance::check(
        &Shakespeare,
        Programs {
            halts: (halts.as_bytes(), b"", b"32"),
            loops: loops.as_bytes(),
            floods: floods.as_bytes(),
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
