// SPDX-License-Identifier: Apache-2.0

//! A light scan of the HCL source for the places where `hcl-edit` and Terraform's
//! parser (`hashicorp/hcl`) read the same text differently.
//!
//! The scan follows the lexical rules of the native syntax: comments, quoted
//! strings, heredocs, template interpolations and directives, brackets and numbers.
//! It does not parse. It does two things:
//!
//! - It finds text Terraform rejects and `hcl-edit` accepts: a line break inside a
//!   quoted string or label, a carriage return that does not start a line break, a
//!   heredoc whose end marker has no line break after it, a dot with nothing after it
//!   on the line, and `.0.1`, which Terraform reads as a number.
//! - It finds text Terraform accepts and `hcl-edit` reads wrongly, and describes how
//!   to feed `hcl-edit` an equivalent text: a bare carriage return inside a line
//!   comment, which Terraform takes as part of the comment and `hcl-edit` as its end
//!   (turned into a space, same length), a heredoc with nothing in it (given an empty
//!   line, so that `hcl-edit` sees its end marker) and an end-marker lookalike inside
//!   a heredoc (given one more character, so that it is not taken for the end).
//!
//! The scan is linear and never panics, whatever the input. Run on text `hcl-edit`
//! has rejected, its answer is only used to say where something is unterminated.

use std::borrow::Cow;

/// How many constructs may be open at once before the scan gives up: `hcl-edit`
/// rejects anything nested that deep, so nothing is lost and the stack stays small.
const MAX_OPEN: usize = 1024;

/// What the scan found wrong.
#[derive(Debug)]
pub(crate) struct LexError {
    /// Byte offset in the text.
    pub at: usize,
    pub message: String,
}

impl LexError {
    fn new(at: usize, message: impl Into<String>) -> Self {
        Self {
            at,
            message: message.into(),
        }
    }
}

/// One change to the text `hcl-edit` is given. Every change is ASCII.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edit {
    /// Replaces the byte at the offset with a space.
    Space(usize),
    /// Inserts the byte before the offset.
    Insert(usize, u8),
}

/// The changes to make to a text so that `hcl-edit` reads it as Terraform does.
#[derive(Debug, Default)]
pub(crate) struct Rewrite {
    edits: Vec<Edit>,
    /// Offsets in the rewritten text of the inserted bytes, in order.
    inserted: Vec<usize>,
}

impl Rewrite {
    /// The text `hcl-edit` should read. It is `text` itself when nothing changes.
    pub fn apply<'a>(&mut self, text: &'a str) -> Cow<'a, str> {
        self.inserted.clear();
        if self.edits.is_empty() {
            return Cow::Borrowed(text);
        }
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len() + self.edits.len());
        let mut from = 0;
        for edit in &self.edits {
            match *edit {
                Edit::Space(at) => {
                    out.extend_from_slice(&bytes[from..at]);
                    out.push(b' ');
                    from = at + 1;
                }
                Edit::Insert(at, byte) => {
                    out.extend_from_slice(&bytes[from..at]);
                    self.inserted.push(out.len());
                    out.push(byte);
                    from = at;
                }
            }
        }
        out.extend_from_slice(&bytes[from..]);
        // Only ASCII was inserted or replaced, at character boundaries.
        match String::from_utf8(out) {
            Ok(rewritten) => Cow::Owned(rewritten),
            Err(_) => {
                self.edits.clear();
                self.inserted.clear();
                Cow::Borrowed(text)
            }
        }
    }

    /// Maps an offset in the rewritten text to the same place in the original.
    pub fn original(&self, offset: usize) -> usize {
        offset - self.inserted.partition_point(|&at| at < offset)
    }

    /// Maps a range in the rewritten text to the original.
    pub fn original_range(&self, range: std::ops::Range<usize>) -> std::ops::Range<usize> {
        self.original(range.start)..self.original(range.end)
    }
}

/// One construct the scan is inside of.
enum Frame<'a> {
    /// `(`, `[` or `{` in code.
    Bracket { open: u8, at: usize },
    /// `${` or `%{` in a quoted string or heredoc; code until its `}`.
    Interpolation { at: usize },
    /// A quoted string, after its opening quote.
    Quoted { at: usize },
    /// A heredoc, after the line break that ends its first line.
    Heredoc {
        marker: &'a str,
        at: usize,
        /// The next byte starts a line of the heredoc.
        line_start: bool,
        /// The next line is the first one.
        first: bool,
    },
}

/// What the scan is reading, from the innermost open construct.
#[derive(Clone, Copy)]
enum Mode {
    Code,
    Quoted,
    Heredoc,
}

fn is_digit(byte: Option<u8>) -> bool {
    byte.is_some_and(|b| b.is_ascii_digit())
}

// Identifier characters, as far as the scan cares: any non-ASCII byte counts.
fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-' || byte >= 0x80
}

fn is_blank(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

/// Scans `text`, and returns what to change in it, or what is wrong with it.
pub(crate) fn scan(text: &str) -> Result<Rewrite, LexError> {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let at = |i: usize| bytes.get(i).copied();
    let mut rewrite = Rewrite::default();
    let mut frames: Vec<Frame> = Vec::new();
    // A closing bracket that closes nothing: `hcl-edit` reports that one better.
    let mut stray_close = false;
    let mut i = 0;
    while i < len {
        if frames.len() > MAX_OPEN {
            return Ok(rewrite);
        }
        let mode = match frames.last() {
            Some(Frame::Quoted { .. }) => Mode::Quoted,
            Some(Frame::Heredoc { .. }) => Mode::Heredoc,
            _ => Mode::Code,
        };
        match mode {
            Mode::Quoted => {
                let b = bytes[i];
                match b {
                    b'"' => {
                        frames.pop();
                        i += 1;
                    }
                    b'\\' => match at(i + 1) {
                        Some(b'\n' | b'\r') | None => i += 1,
                        Some(_) => i += 2,
                    },
                    b'\n' | b'\r' => {
                        return Err(LexError::new(
                            i,
                            "a quoted string cannot contain a line break: end the string \
                             first, or write \\n",
                        ));
                    }
                    b'$' | b'%' => i = template_open(bytes, i, &mut frames),
                    _ => i += 1,
                }
            }
            Mode::Heredoc => {
                i = heredoc_step(text, i, &mut frames, &mut rewrite)?;
            }
            Mode::Code => {
                let b = bytes[i];
                match b {
                    b' ' | b'\t' | b'\n' => i += 1,
                    b'\r' => {
                        if at(i + 1) == Some(b'\n') {
                            i += 2;
                        } else {
                            return Err(LexError::new(
                                i,
                                "a carriage return must be followed by a line feed",
                            ));
                        }
                    }
                    b'#' => i = line_comment(bytes, i + 1, &mut rewrite),
                    b'/' if at(i + 1) == Some(b'/') => {
                        i = line_comment(bytes, i + 2, &mut rewrite);
                    }
                    b'/' if at(i + 1) == Some(b'*') => match text[i + 2..].find("*/") {
                        Some(end) => i += 2 + end + 2,
                        None => return Err(LexError::new(i, "unterminated comment")),
                    },
                    b'"' => {
                        frames.push(Frame::Quoted { at: i });
                        i += 1;
                    }
                    b'<' if at(i + 1) == Some(b'<') => {
                        i = heredoc_start(text, i, &mut frames);
                    }
                    b'(' | b'[' | b'{' => {
                        frames.push(Frame::Bracket { open: b, at: i });
                        i += 1;
                    }
                    b')' | b']' | b'}' => {
                        let closes = match frames.last() {
                            Some(Frame::Bracket { open, .. }) => {
                                matches!((*open, b), (b'(', b')') | (b'[', b']') | (b'{', b'}'))
                            }
                            Some(Frame::Interpolation { .. }) => b == b'}',
                            _ => false,
                        };
                        if closes {
                            frames.pop();
                        } else {
                            stray_close = true;
                        }
                        i += 1;
                    }
                    b'.' => {
                        // A line break after a dot is only an error where line breaks
                        // end the statement: not inside `(`, `[` or a template.
                        let significant = matches!(
                            frames.last(),
                            None | Some(Frame::Bracket { open: b'{', .. })
                        );
                        i = dot(bytes, i, significant)?;
                    }
                    b'0'..=b'9' => i = number(bytes, i)?,
                    _ if is_ident(b) => {
                        while at(i).is_some_and(is_ident) {
                            i += 1;
                        }
                    }
                    _ => i += 1,
                }
            }
        }
    }
    match frames.last() {
        None => Ok(rewrite),
        Some(Frame::Quoted { at }) => Err(LexError::new(*at, "unterminated quoted string")),
        Some(Frame::Heredoc { marker, at, .. }) => Err(LexError::new(
            *at,
            format!("unterminated heredoc: its end marker `{marker}` is missing"),
        )),
        Some(Frame::Interpolation { at }) => Err(LexError::new(
            *at,
            "unterminated template interpolation or directive: its closing brace is missing",
        )),
        Some(Frame::Bracket { open, at }) if !stray_close => Err(LexError::new(
            *at,
            format!("unclosed `{}`", char::from(*open)),
        )),
        Some(Frame::Bracket { .. }) => Ok(rewrite),
    }
}

/// At a `$` or `%` in a quoted string or heredoc: skips an escaped `$${` or `%%{`,
/// opens an interpolation or directive at `${` or `%{`. Returns the next offset.
fn template_open(bytes: &[u8], i: usize, frames: &mut Vec<Frame>) -> usize {
    let c = bytes[i];
    match (bytes.get(i + 1), bytes.get(i + 2)) {
        (Some(&next), Some(b'{')) if next == c => i + 3,
        (Some(b'{'), _) => {
            frames.push(Frame::Interpolation { at: i });
            i + 2
        }
        _ => i + 1,
    }
}

/// After the `#` or `//` of a line comment: returns the offset of the line feed that
/// ends it. A carriage return that does not start a line break is part of the comment
/// in Terraform; `hcl-edit` would end the comment there, so it is given a space.
fn line_comment(bytes: &[u8], mut i: usize, rewrite: &mut Rewrite) -> usize {
    while i < bytes.len() && bytes[i] != b'\n' {
        if bytes[i] == b'\r' && bytes.get(i + 1) != Some(&b'\n') {
            rewrite.edits.push(Edit::Space(i));
        }
        i += 1;
    }
    i
}

/// At a `.`: rejects what Terraform rejects after it, and returns the next offset.
/// `significant` is whether a line break would end the statement.
fn dot(bytes: &[u8], i: usize, significant: bool) -> Result<usize, LexError> {
    let at = |j: usize| bytes.get(j).copied();
    if bytes[i..].starts_with(b"...") {
        return Ok(i + 3);
    }
    let mut j = i + 1;
    while at(j).is_some_and(is_blank) {
        j += 1;
    }
    if significant
        && (matches!(at(j), Some(b'\n' | b'\r' | b'#'))
            || (at(j) == Some(b'/') && at(j + 1) == Some(b'/')))
    {
        return Err(LexError::new(
            i,
            "an attribute name or an index must follow the dot on the same line",
        ));
    }
    let mut end = i + 1;
    while is_digit(at(end)) {
        end += 1;
    }
    if end > i + 1 && at(end) == Some(b'.') && is_digit(at(end + 1)) {
        return Err(LexError::new(
            i,
            "`.N.M` reads as the number N.M, not as two indexes: write `[N][M]`",
        ));
    }
    Ok(end)
}

/// At a digit: returns the offset after the number. Terraform reads `1.2.3` as one
/// number literal and rejects it.
fn number(bytes: &[u8], start: usize) -> Result<usize, LexError> {
    let at = |j: usize| bytes.get(j).copied();
    let mut i = start;
    while is_digit(at(i)) {
        i += 1;
    }
    if at(i) == Some(b'.') && is_digit(at(i + 1)) {
        i += 1;
        while is_digit(at(i)) {
            i += 1;
        }
    }
    if matches!(at(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(at(j), Some(b'+' | b'-')) {
            j += 1;
        }
        if is_digit(at(j)) {
            while is_digit(at(j)) {
                j += 1;
            }
            i = j;
        }
    }
    if at(i) == Some(b'.') && is_digit(at(i + 1)) {
        return Err(LexError::new(start, "invalid number literal"));
    }
    Ok(i)
}

/// At `<<`: opens a heredoc if a marker and a line break follow. Returns the next
/// offset.
fn heredoc_start<'a>(text: &'a str, i: usize, frames: &mut Vec<Frame<'a>>) -> usize {
    let bytes = text.as_bytes();
    let mut j = i + 2;
    if bytes.get(j) == Some(&b'-') {
        j += 1;
    }
    let marker_start = j;
    while bytes.get(j).copied().is_some_and(is_ident) {
        j += 1;
    }
    if j == marker_start {
        return i + 2;
    }
    let marker = &text[marker_start..j];
    match (bytes.get(j), bytes.get(j + 1)) {
        (Some(b'\n'), _) => j += 1,
        (Some(b'\r'), Some(b'\n')) => j += 2,
        _ => return i + 2,
    }
    frames.push(Frame::Heredoc {
        marker,
        at: i,
        line_start: true,
        first: true,
    });
    j
}

/// One step inside a heredoc, at offset `i`. Returns the next offset.
///
/// Terraform ends a heredoc at a line that is, apart from white space of any kind
/// (Unicode white space, trimmed from both ends), the end marker. `hcl-edit` ends it
/// at a marker preceded by spaces or tabs and followed by anything but an identifier
/// character, and never on the first line. Where the two differ, the line is
/// rewritten for `hcl-edit` to the same length, or with one character more.
fn heredoc_step(
    text: &str,
    i: usize,
    frames: &mut Vec<Frame>,
    rewrite: &mut Rewrite,
) -> Result<usize, LexError> {
    let bytes = text.as_bytes();
    let Some(Frame::Heredoc {
        marker,
        line_start,
        first,
        ..
    }) = frames.last_mut()
    else {
        return Ok(i + 1);
    };
    if *line_start {
        *line_start = false;
        let was_first = std::mem::replace(first, false);
        let rest = &text[i..];
        let line = rest.find('\n').map_or(rest, |n| &rest[..=n]);
        let lead = line.len() - line.trim_start().len();
        if line.trim() == *marker {
            if !line.ends_with('\n') {
                return Err(LexError::new(
                    i + lead,
                    format!(
                        "the end marker `{marker}` of the heredoc must be followed by a line break"
                    ),
                ));
            }
            if was_first {
                // Nothing in the heredoc: `hcl-edit` finds the end marker only after a
                // line break, so give it an empty line.
                rewrite.edits.push(Edit::Insert(i, b'\n'));
            }
            // White space `hcl-edit` does not know before and after the marker.
            let after = i + lead + marker.len();
            let trailing = &line[lead + marker.len()..line.len() - 1];
            let trailing = trailing.strip_suffix('\r').unwrap_or(trailing);
            if trailing.contains('\r') {
                return Err(LexError::new(
                    after + trailing.find('\r').unwrap_or(0),
                    "a carriage return must be followed by a line feed",
                ));
            }
            let outer = line[..lead]
                .char_indices()
                .map(|(at, c)| (i + at, c))
                .chain(trailing.char_indices().map(|(at, c)| (after + at, c)));
            for (at, c) in outer {
                if c != ' ' && c != '\t' {
                    rewrite
                        .edits
                        .extend((at..at + c.len_utf8()).map(Edit::Space));
                }
            }
            frames.pop();
            return Ok(i + line.len() - 1);
        }
        let blanks = rest.bytes().take_while(|&b| is_blank(b)).count();
        let end = i + blanks + marker.len();
        if bytes[i + blanks..].starts_with(marker.as_bytes())
            && !bytes.get(end).copied().is_some_and(is_ident)
        {
            // Text follows the marker: Terraform does not end the heredoc here,
            // `hcl-edit` does. Make the line something else for `hcl-edit`.
            rewrite.edits.push(Edit::Insert(end, b'_'));
        }
        return Ok(i);
    }
    match bytes[i] {
        b'\n' => {
            *line_start = true;
            Ok(i + 1)
        }
        b'\r' => {
            if bytes.get(i + 1) == Some(&b'\n') {
                *line_start = true;
                Ok(i + 2)
            } else {
                Err(LexError::new(
                    i,
                    "a carriage return must be followed by a line feed",
                ))
            }
        }
        b'$' | b'%' => Ok(template_open(bytes, i, frames)),
        _ => Ok(i + 1),
    }
}
