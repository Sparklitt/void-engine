//! The target port: a target turns the checked IR, its words and assets into files, so the core
//! names no target. Pure; [`check_files`] refuses a path that could leave the output folder.

pub mod conformance;

use std::collections::BTreeMap;

use void_ir::{Id, MessageRef, Site, TokenValue};

/// Tokens by theme id, then by token name.
pub type Themed = BTreeMap<Id, BTreeMap<Id, TokenValue>>;

/// Where the words of a locale come from.
pub trait Words {
    /// The locale's BCP 47 tag.
    fn lang(&self) -> &str;
    /// A message with its arguments, as plain text; `None` when the locale lacks it.
    fn text(&self, message: &MessageRef) -> Option<String>;
}

/// Where a message shows a data field, the runtime fills it in: a `Words` port writes the field
/// `name` of an [`void_ir::Arg::Field`] argument as `FIELD_OPEN name FIELD_CLOSE`, private-use characters no message
/// holds, and a target turns each into its own placeholder.
pub const FIELD_OPEN: char = '\u{E000}';
/// The end of a data field (see [`FIELD_OPEN`]).
pub const FIELD_CLOSE: char = '\u{E001}';

/// One locale a target writes: its words and its text direction (`ltr` or `rtl`, E09).
pub struct Locale<'a> {
    /// Its words.
    pub words: &'a dyn Words,
    /// Its direction.
    pub dir: String,
}

/// What every target is given.
pub struct Input<'a> {
    /// The site, unified, with every slot filled and every instance checked against its contract.
    pub site: &'a Site,
    /// The same site as S-expressions.
    pub sexpr: &'a str,
    /// Every locale, the source locale first; it is written at the root, the others under their tag.
    pub locales: Vec<Locale<'a>>,
    /// The theme ids the stylesheet defines.
    pub themes: Vec<String>,
    /// Each theme's own tokens by theme id, typed as their names say (see [`Themed`]), for a target that writes
    /// a theme of its own; the site's computed tokens are in [`Input::site`].
    pub theme_tokens: Themed,
    /// The published stylesheet's path, when the build wrote one.
    pub stylesheet: Option<String>,
    /// The published runtime's path, when the build wrote one.
    pub script: Option<String>,
    /// The published behaviour runtime's path, when the site has behaviour.
    pub behaviour: Option<String>,
    /// The file name each locale's error page also goes to.
    pub error_page: String,
}

/// A file a target writes: its path under the target's output folder and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Segments of `a-z`, `0-9`, `.`, `_` and `-` joined by `/`; never `.` or `..` (E113).
    pub path: String,
    /// Its content.
    pub bytes: Vec<u8>,
}

/// A target: the checked site in, its files out, in path order.
pub trait Target {
    /// Writes every file of the site.
    ///
    /// # Errors
    /// [`TargetError`] when the site cannot be written: never a file with a word or a part left out.
    fn render(&self, input: &Input) -> Result<Vec<File>, TargetError>;
}

/// Why a target could not write the site. Ids and kinds only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetError {
    /// The S-expressions are no IR site.
    Input,
    /// A page could not be written.
    Page {
        /// The page.
        page: Id,
        /// What went wrong.
        fault: Fault,
    },
    /// A theme lacks a token the target draws with, or holds it as another kind of value.
    Theme {
        /// The theme.
        theme: Id,
    },
}

/// What went wrong on a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The site has no page of that id.
    UnknownPage,
    /// A route prop names a page without a route.
    UnknownRoute,
    /// The words lack a message the page shows (E116: never written as its id or left out).
    UnknownMessage,
    /// A slot is still empty: the build fills slots before any target runs.
    Slot,
    /// The target cannot draw a component of this kind.
    Unsupported(Id),
    /// An endpoint the site's config does not name (E122).
    UnknownEndpoint,
    /// The site breaks a rule the build checks before any target runs (a contract, a ref, a data field).
    Invalid,
    /// The target has no equivalent of this action or event : refused, never dropped.
    Behaviour(Id),
    /// Two different things of the page or site would get one name in the target's own spelling.
    Name,
    /// The page does not fit the target's bounds: a box with no room inside, or a picture past its largest side.
    Size,
}

/// Why a list of files cannot be written. Positions only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileError {
    /// E113: the path at this index is empty, absolute, has an empty, `.` or `..` segment, or another character.
    Path(usize),
    /// E114: the path at this index is not after the one before it: two files share a path, or the list is not
    /// in path order.
    Order(usize),
}

/// Checks that every path stays under the output folder and the paths are strictly ascending.
///
/// # Errors
/// The first [`FileError`].
pub fn check_files(files: &[File]) -> Result<(), FileError> {
    for (i, file) in files.iter().enumerate() {
        if !safe(&file.path) {
            return Err(FileError::Path(i));
        }
        if i > 0 && files.get(i - 1).is_some_and(|before| before.path >= file.path) {
            return Err(FileError::Order(i));
        }
    }
    Ok(())
}

fn safe(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'))
        })
}

impl std::fmt::Display for TargetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for TargetError {}
