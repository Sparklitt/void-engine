//! Our own `ArnoldC` programs (`tests/programs/`), one per area of the language, with the bytes the `ArnoldC` jar
//! (commit 62509d2) printed for each on `OpenJDK` 21: never from this crate.
//! Then programs the jar refuses or compiles into a class the JVM will not load, each beside the error the jar gave,
//! refused here by kind; what we refuse on purpose; and the port's conformance suite.

use std::fmt::Write as _;

use void_arnoldc::Arnoldc;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

fn run(program: &str, input: &str) -> Result<String, RunError> {
    Arnoldc
        .run(program.as_bytes(), input.as_bytes(), Budget::default())
        .map(|r| String::from_utf8_lossy(&r.output).into_owned())
}

fn refused(program: &str, input: &str) -> Option<&'static str> {
    match run(program, input) {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

fn kind(program: &str) -> Option<&'static str> {
    refused(program, "")
}

fn main(body: &str) -> String {
    format!("IT'S SHOWTIME\n{body}\nYOU HAVE BEEN TERMINATED\n")
}

fn method(name: &str, body: &str) -> String {
    format!("LISTEN TO ME VERY CAREFULLY {name}\n{body}\nHASTA LA VISTA, BABY\n")
}

macro_rules! reference {
    ($($name:ident),*) => {$(
        #[test]
        fn $name() {
            let program = include_str!(concat!("programs/", stringify!($name), ".arnoldc"));
            let output = include_str!(concat!("programs/", stringify!($name), ".out"));
            assert_eq!(run(program, "").unwrap(), output);
        }
    )*};
}

reference!(arithmetic, logic, control, methods, text);

/// `Scanner.nextInt` skips Java's whitespace and reads the first number.
#[test]
fn input() {
    let program = include_str!("programs/input.arnoldc");
    let output = include_str!("programs/input.out");
    assert_eq!(run(program, " \t41 7\n").unwrap(), output);
}

const IF: &str = "BECAUSE I'M GOING TO SAY PLEASE @I LIED\nYOU HAVE NO RESPECT FOR LOGIC";
const LOOP: &str = "STICK AROUND @I LIED\nCHILL";
const READ: &str = "HEY CHRISTMAS TREE x\nYOU SET US UP 0\nGET YOUR ASS TO MARS x\nDO IT NOW\n\
    I WANT TO ASK YOU A BUNCH OF QUESTIONS AND I WANT TO HAVE THEM ANSWERED IMMEDIATELY";
const X: &str = "HEY CHRISTMAS TREE x\nYOU SET US UP 3";

/// E62: what the jar refuses (its parser or checks), or compiles into a class the JVM rejects; each comment gives
/// the jar's error.
#[test]
fn what_the_jar_refuses_is_refused() {
    let cases: [(String, &str); 18] = [
        // WHAT THE FUCK DID I DO WRONG
        (main("talk to the hand 1"), "syntax"),
        (main("TALK TO THE HAND \"a\\b\""), "syntax"),
        (format!("\n{}", main("")), "syntax"),
        (String::new(), "syntax"),
        // ParserRuntimeException: the literal is past an int
        (main("TALK TO THE HAND 3000000000"), "literal-range"),
        // NoSuchMethodException: p.main
        (method("f", ""), "no-main"),
        // ClassFormatError: Duplicate method name
        (main("") + &main(""), "duplicate-method"),
        (main("") + &method("main", ""), "duplicate-method"),
        // VerifyError: Operand stack underflow
        (main("DO IT NOW main"), "call-main"),
        // VARIABLE: q NOT DECLARED!; VerifyError: Bad local variable type (main's, or itself)
        (main("TALK TO THE HAND q"), "undeclared-variable"),
        (
            main("HEY CHRISTMAS TREE g\nYOU SET US UP 5\nDO IT NOW f") + &method("f", "TALK TO THE HAND g"),
            "undeclared-variable",
        ),
        (main("HEY CHRISTMAS TREE a\nYOU SET US UP a"), "undeclared-variable"),
        // METHOD: g NOT DECLARED!
        (main("DO IT NOW g"), "undeclared-method"),
        // INVALID NUMBER OF ARGUMENTS WHEN CALLING METHOD: f
        (main("DO IT NOW f 1") + &method("f", ""), "arity"),
        // CANNOT ASSIGN VALUE TO VARIABLE r, METHOD f IS A TYPE OF VOID
        (
            main("HEY CHRISTMAS TREE r\nYOU SET US UP 0\nGET YOUR ASS TO MARS r\nDO IT NOW f") + &method("f", ""),
            "void-value",
        ),
        // VOID METHOD: f CANNOT RETURN AN ARGUMENT
        (main("") + &method("f", "I'LL BE BACK 1"), "return-value"),
        // METHOD: p NOT DECLARED! (the class's name, looked up as main's)
        (main("I'LL BE BACK"), "return-in-main"),
        // DUPLICATE VARIABLE: a
        (
            main("")
                + &method(
                    "f",
                    "I NEED YOUR CLOTHES YOUR BOOTS AND YOUR MOTORCYCLE a\nHEY CHRISTMAS TREE a\nYOU SET US UP 1",
                ),
            "duplicate-variable",
        ),
    ];
    for (program, expected) in cases {
        assert_eq!(kind(&program), Some(expected), "{program}");
    }
}

/// E62: the stack map frames the jar writes by hand; where they break, the jar or the JVM refuses the class.
#[test]
fn what_the_jar_cannot_frame_is_refused() {
    let cases: [(String, &str); 4] = [
        // IllegalStateException: two frames at one offset
        (main(&format!("{X}\n{IF}\n{LOOP}")), "loop-placement"),
        (
            main(&format!(
                "BECAUSE I'M GOING TO SAY PLEASE 0\nBULLSHIT\n{LOOP}\nYOU HAVE NO RESPECT FOR LOGIC"
            )),
            "loop-placement",
        ),
        // VerifyError: Inconsistent stackmap frames (a return copies the method's first frame, without `m`)
        (
            main("")
                + &method(
                    "f",
                    "HEY CHRISTMAS TREE m\nYOU SET US UP 7\nBECAUSE I'M GOING TO SAY PLEASE m\nI'LL BE BACK\n\
                     YOU HAVE NO RESPECT FOR LOGIC",
                ),
            "return-frame",
        ),
        // VerifyError: Inconsistent stackmap frames (`x` unset on the other branch)
        (
            main(&format!(
                "BECAUSE I'M GOING TO SAY PLEASE 1\n{X}\nYOU HAVE NO RESPECT FOR LOGIC\nTALK TO THE HAND x"
            )),
            "declaration-place",
        ),
    ];
    for (program, expected) in cases {
        assert_eq!(kind(&program), Some(expected), "{program}");
    }
}

/// E62: what the jar refuses while running: a division by zero, a read with nothing to read or no number, a second
/// read (the first `Scanner` buffered the input), a method past the 100 local slots the jar gives each.
#[test]
fn what_the_jvm_refuses_is_refused() {
    let divide = main(
        "HEY CHRISTMAS TREE x\nYOU SET US UP 1\nGET TO THE CHOPPER x\nHERE IS MY INVITATION x\nI LET HIM GO 0\nENOUGH TALK",
    );
    assert_eq!(refused(&divide, ""), Some("division-by-zero"));
    assert_eq!(refused(&main(READ), " \n"), Some("input-empty"));
    assert_eq!(refused(&main(READ), "abc"), Some("input-number"));
    assert_eq!(refused(&main(READ), "2147483648"), Some("input-number"));
    let read = READ.rsplit('\n').next().unwrap();
    let twice = format!("{READ}\nGET YOUR ASS TO MARS x\nDO IT NOW\n{read}");
    assert_eq!(refused(&main(&twice), "42\n7\n"), Some("input-spent"));
    let mut many = String::new();
    for i in 0..=100 {
        writeln!(many, "HEY CHRISTMAS TREE v{i}\nYOU SET US UP 1").unwrap();
    }
    assert_eq!(kind(&main(&many)), Some("locals"));
}

/// E62, E63: what the jar runs but we refuse on purpose. A number outside 16 bits (the jar's `SIPUSH` keeps its low
/// 16: 40000 prints -25536), a declaration after other statements (the jar's frames then depend on the paths), a
/// statement after a return, a byte outside ASCII, nesting past 128, a program past 32 KiB.
#[test]
fn what_the_jar_cannot_settle_is_refused() {
    assert_eq!(kind(&main("TALK TO THE HAND 40000")), Some("literal-range"));
    assert_eq!(kind(&main("TALK TO THE HAND -32769")), Some("literal-range"));
    assert_eq!(run(&main("TALK TO THE HAND -32768"), "").unwrap(), "-32768\n");
    let late = main("TALK TO THE HAND 1\nHEY CHRISTMAS TREE x\nYOU SET US UP 2");
    assert_eq!(kind(&late), Some("declaration-place"));
    let after = main("") + &method("f", "I'LL BE BACK\nTALK TO THE HAND 1");
    assert_eq!(kind(&after), Some("unreachable"));
    assert_eq!(kind(&main("TALK TO THE HAND \"caf\u{e9}\"")), Some("code-point"));
    let deep = format!("{}{}", "STICK AROUND 1\n".repeat(200), "CHILL\n".repeat(200));
    assert_eq!(kind(&main(&deep)), Some("depth"));
    let calls = main("DO IT NOW d 200")
        + &method(
            "d",
            "I NEED YOUR CLOTHES YOUR BOOTS AND YOUR MOTORCYCLE n\nBECAUSE I'M GOING TO SAY PLEASE n\n\
             GET TO THE CHOPPER n\nHERE IS MY INVITATION n\nGET DOWN 1\nENOUGH TALK\nDO IT NOW d n\n\
             YOU HAVE NO RESPECT FOR LOGIC",
        );
    assert_eq!(kind(&calls), Some("depth"));
    assert_eq!(kind(&main(&"TALK TO THE HAND 1\n".repeat(2000))), Some("program-size"));
}

#[test]
fn the_port_holds() {
    let halts = main("TALK TO THE HAND \"HAI\"\nTALK TO THE HAND 42");
    let loops = main("STICK AROUND @NO PROBLEMO\nCHILL");
    let floods = main("STICK AROUND @NO PROBLEMO\nTALK TO THE HAND \"x\"\nCHILL");
    let failures = conformance::check(
        &Arnoldc,
        Programs {
            halts: (halts.as_bytes(), b"", b"HAI\n42\n"),
            loops: loops.as_bytes(),
            floods: floods.as_bytes(),
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
