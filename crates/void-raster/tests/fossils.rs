//! Fossils from another encoder: the bare images are `ImageMagick`'s, the boxes were written by a Python script from
//! the box layout in the crate docs (`zlib.crc32`, `struct.pack`), so neither the images nor the checksums come from
//! the code under test. Each case runs in all three containers.

use void_raster::Raster;
use void_stage::conformance::{self, Programs};
use void_stage::{Budget, Interpreter, RunError};

const EXTS: [&str; 3] = ["png", "jpg", "avif"];

macro_rules! samples {
    ($($name:literal),* $(,)?) => { [$(($name, include_bytes!(concat!("samples/", $name)).as_slice())),*] };
}

/// Every sample, by file name (the core reads no files, so they are compiled in).
const SAMPLES: [(&str, &[u8]); 23] = samples!(
    "bare.png",
    "bare.jpg",
    "bare.avif",
    "boxed.png",
    "boxed.jpg",
    "boxed.avif",
    "twice.png",
    "twice.jpg",
    "twice.avif",
    "flipped.png",
    "flipped.jpg",
    "flipped.avif",
    "version.png",
    "version.jpg",
    "version.avif",
    "short.png",
    "short.jpg",
    "short.avif",
    "cut.png",
    "cut.avif",
    "payload.json",
    "not-an-image.txt",
    "flood.jpg",
);

#[expect(
    clippy::expect_used,
    reason = "a misspelt sample name is a broken test, and should stop it"
)]
fn sample(name: &str) -> Vec<u8> {
    SAMPLES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, b)| b.to_vec())
        .expect("a sample of that name")
}

fn read(file: &[u8]) -> Result<Vec<u8>, RunError> {
    Raster.run(file, b"", Budget::default()).map(|r| r.output)
}

fn kind(file: &[u8]) -> Option<&'static str> {
    match read(file) {
        Err(RunError::Program { kind, .. }) => Some(kind),
        _ => None,
    }
}

#[test]
fn the_box_is_read_in_every_container() {
    for ext in EXTS {
        assert_eq!(
            read(&sample(&format!("boxed.{ext}"))).unwrap(),
            sample("payload.json"),
            "{ext}"
        );
    }
}

/// E04: an optimizer stripped the box; E03: the box is there but damaged. Each a typed error, never a guess.
#[test]
fn a_missing_or_damaged_box_is_refused() {
    for ext in EXTS {
        for (name, want) in [
            ("bare", "no-payload"),
            ("twice", "repeated-payload"),
            ("flipped", "checksum"),
            ("version", "payload-version"),
            ("short", "payload-length"),
        ] {
            assert_eq!(kind(&sample(&format!("{name}.{ext}"))), Some(want), "{name}.{ext}");
        }
    }
    // A cut PNG loses its IEND and an AVIF its box's end; a JPEG's box comes before the scan, which is not read.
    assert_eq!(kind(&sample("cut.png")), Some("image"));
    assert_eq!(kind(&sample("cut.avif")), Some("image"));
    assert_eq!(kind(&sample("not-an-image.txt")), Some("image"));
    assert_eq!(kind(b""), Some("image"));
}

#[test]
fn the_port_holds() {
    // Reading always halts: "looping" is a fossil with more bytes than the small budget's steps, "flooding" one whose
    // payload is longer than its bytes.
    let boxed = sample("boxed.png");
    let mut big = sample("boxed.avif");
    big.extend(std::iter::repeat_n(0, 20_000).flat_map(|_: u8| [0, 0, 0, 8, b'f', b'r', b'e', b'e']));
    let failures = conformance::check(
        &Raster,
        Programs {
            halts: (&boxed, b"", &sample("payload.json")),
            loops: &big,
            floods: &sample("flood.jpg"),
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
