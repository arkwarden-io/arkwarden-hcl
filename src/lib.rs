// SPDX-License-Identifier: Apache-2.0

//! HCL parser for ArkWarden.
//!
//! [`parse`] reads one HCL file and returns its blocks and attributes, nested, with
//! the exact position of each in the source. Parsing is done by `hcl-edit`, which
//! follows the HCL native syntax specification; this crate only flattens its tree
//! into plain data that serialises to JSON and crosses into JavaScript as is.
//!
//! Positions are given the way a JavaScript caller needs them: `offset` counts
//! UTF-16 code units from the start of the source (so `source.slice(start.offset,
//! end.offset)` returns the text), `line` and `column` are 1-based and `column`
//! also counts UTF-16 code units. `byte` is the UTF-8 byte offset, for Rust callers.
//! Expressions are returned as their source text: nothing is evaluated.

use hcl_edit::Span;
use hcl_edit::structure::{BlockLabel, Body, Structure};
use serde::Serialize;

mod lexical;
#[cfg(target_arch = "wasm32")]
mod wasm;

/// A position in the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Position {
    /// 1-based line.
    pub line: u32,
    /// 1-based column, in UTF-16 code units.
    pub column: u32,
    /// Offset from the start of the source, in UTF-16 code units.
    pub offset: u32,
    /// Offset from the start of the source, in UTF-8 bytes.
    pub byte: u32,
}

/// A range of the source, `start` inclusive and `end` exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

/// One parsed file: its top-level attributes and blocks, in source order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Document {
    pub attributes: Vec<Attribute>,
    pub blocks: Vec<Block>,
}

/// An attribute, `name = expression`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Attribute {
    pub name: String,
    /// The expression's source text, exactly as written.
    pub expression: String,
    /// The whole attribute, from the name to the end of the expression.
    pub range: Range,
    /// The name alone.
    pub name_range: Range,
    /// The expression alone.
    pub expression_range: Range,
}

/// A block, `type "label" ... { body }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Block {
    /// The block type, such as `resource`, `module` or `lifecycle`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The labels, unquoted.
    pub labels: Vec<String>,
    /// The whole block, from the type to the closing brace.
    pub range: Range,
    /// The block type alone.
    pub type_range: Range,
    /// Each label as written, quotes included.
    pub label_ranges: Vec<Range>,
    pub attributes: Vec<Attribute>,
    pub blocks: Vec<Block>,
}

/// Why a source could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParseError {
    pub message: String,
    /// 1-based line.
    pub line: u32,
    /// 1-based column, in UTF-16 code units, like [`Position::column`].
    pub column: u32,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for ParseError {}

/// The largest source [`parse`] reads, in bytes.
///
/// A source over this is an error before anything is parsed. The limit keeps a hostile
/// or generated file from using the memory of the process: the result holds about six
/// ranges for every block and the parser is synchronous, so a file of nothing but empty
/// blocks takes about two seconds and 450 MB at this size, as a JavaScript object, and
/// the cost grows faster than the size beyond it (60 s and 1.4 GB at twice the size). A
/// real Terraform file is a few tens of kilobytes.
pub const MAX_SOURCE_BYTES: usize = 1024 * 1024;

/// Parses one HCL file.
///
/// A source over [`MAX_SOURCE_BYTES`] is an error.
///
/// A leading UTF-8 byte order mark is accepted, as Terraform accepts it: it counts
/// towards `offset` and `byte` but not towards `column`, so the first token is still
/// at column 1.
///
/// The source is checked as Terraform's parser checks it, where `hcl-edit` is more
/// lenient: a line break in a quoted string or label, a carriage return that does not
/// start a line break, a heredoc whose end marker has no line break after it, a dot
/// followed by a line break and `.0.1` (Terraform reads `0.1` as a number) are errors.
/// The underlying parser is stricter than Terraform's in a few places, and rejects
/// source Terraform accepts: blocks and expressions nested more than 64 deep, more
/// than 128 chained binary operators, an object that repeats a key, a number such as
/// `1e99999` that is out of range, and a legacy index written with an exponent or
/// leading zeros (`x.1e5`, `x.007`).
///
/// Only the native syntax is read, not JSON syntax (`.tf.json`).
pub fn parse(source: &str) -> Result<Document, ParseError> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(ParseError {
            message: format!(
                "the source is {} bytes, over the limit of {MAX_SOURCE_BYTES} bytes",
                source.len()
            ),
            line: 1,
            column: 1,
        });
    }
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    let bom = source.len() - text.len();
    let fail = |at: usize, message: &str| error_at(text, at, message);
    let mut rewrite = lexical::scan(text).map_err(|err| fail(err.at, &err.message))?;
    let parsed = rewrite.apply(text);
    let body = hcl_edit::parser::parse_body(&parsed)
        .map_err(|err| fail(rewrite.original(err.location().offset()), err.message()))?;
    let index = LineIndex::new(source, bom);
    let (attributes, blocks) = convert_body(&body, text, &index, &rewrite)?;
    Ok(Document { attributes, blocks })
}

/// An error at a byte offset of `text`, with its line and its column in UTF-16 units.
fn error_at(text: &str, at: usize, message: &str) -> ParseError {
    // Native syntax never starts with a brace: this is `.tf.json`.
    let json = text.trim_start().starts_with('{');
    let (at, message) = if json {
        let brace = text.len() - text.trim_start().len();
        (
            brace,
            "this looks like JSON syntax (.tf.json), which is not supported: only the \
             native HCL syntax is read"
                .to_owned(),
        )
    } else {
        (at, message.to_owned())
    };
    let at = text.floor_char_boundary(at.min(text.len()));
    let before = &text[..at];
    let line_start = before.rfind('\n').map_or(0, |n| n + 1);
    ParseError {
        message,
        line: to_u32(before.matches('\n').count() + 1),
        column: to_u32(text[line_start..at].encode_utf16().count() + 1),
    }
}

fn convert_body(
    body: &Body,
    text: &str,
    index: &LineIndex,
    rewrite: &lexical::Rewrite,
) -> Result<(Vec<Attribute>, Vec<Block>), ParseError> {
    let mut attributes = Vec::new();
    let mut blocks = Vec::new();
    for structure in body.iter() {
        match structure {
            Structure::Attribute(attr) => {
                let name_span = span_of(&attr.key, "attribute name", rewrite)?;
                let mut value_span = span_of(&attr.value, "attribute value", rewrite)?;
                // Terraform ends a heredoc at the end of its marker's line, so white
                // space after the marker is part of the expression, as it is not
                // after any other expression.
                if text[value_span.clone()].starts_with("<<") {
                    let tail = &text[value_span.end..];
                    let blank = tail
                        .find(|c: char| !c.is_whitespace() || c == '\n' || c == '\r')
                        .unwrap_or(tail.len());
                    value_span.end += blank;
                }
                attributes.push(Attribute {
                    name: attr.key.as_str().to_owned(),
                    expression: text[value_span.clone()].to_owned(),
                    range: index.range(name_span.start..value_span.end),
                    name_range: index.range(name_span),
                    expression_range: index.range(value_span),
                });
            }
            Structure::Block(block) => {
                let type_span = span_of(&block.ident, "block type", rewrite)?;
                let block_span = span_of(block, "block", rewrite)?;
                let (attrs, nested) = convert_body(&block.body, text, index, rewrite)?;
                let mut label_ranges = Vec::new();
                for label in &block.labels {
                    label_ranges.push(index.range(label_span(label, rewrite)?));
                }
                blocks.push(Block {
                    kind: block.ident.as_str().to_owned(),
                    labels: block.labels.iter().map(|l| l.as_str().to_owned()).collect(),
                    range: index.range(type_span.start..block_span.end),
                    type_range: index.range(type_span),
                    label_ranges,
                    attributes: attrs,
                    blocks: nested,
                });
            }
        }
    }
    Ok((attributes, blocks))
}

fn label_span(
    label: &BlockLabel,
    rewrite: &lexical::Rewrite,
) -> Result<std::ops::Range<usize>, ParseError> {
    match label {
        BlockLabel::Ident(ident) => span_of(ident, "block label", rewrite),
        BlockLabel::String(string) => span_of(string, "block label", rewrite),
    }
}

// hcl-edge sets a span on every node it parses; only nodes built in code lack one,
// and this crate never builds any. If that ever changed, a WebAssembly caller would
// get a trap instead of an error, so report it as a parse error rather than panic.
fn span_of(
    node: &impl Span,
    what: &str,
    rewrite: &lexical::Rewrite,
) -> Result<std::ops::Range<usize>, ParseError> {
    node.span()
        .map(|span| rewrite.original_range(span))
        .ok_or_else(|| ParseError {
            message: format!("the parser returned a {what} without a position"),
            line: 1,
            column: 1,
        })
}

// `parse` refuses sources over MAX_SOURCE_BYTES, so every offset fits.
fn to_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Maps UTF-8 byte offsets to lines and UTF-16 offsets.
struct LineIndex {
    /// Bytes of byte order mark before the text the parser saw.
    bom: usize,
    /// UTF-16 offset of each byte offset that starts a character, and of the end.
    utf16_at_byte: Vec<u32>,
    /// Byte offset of the start of each line.
    line_starts: Vec<usize>,
}

impl LineIndex {
    fn new(source: &str, bom: usize) -> Self {
        let mut utf16_at_byte = vec![0; source.len() + 1];
        // The byte order mark takes no column, as in Terraform's parser.
        let mut line_starts = vec![bom];
        let mut utf16 = 0u32;
        for (byte, ch) in source.char_indices() {
            utf16_at_byte[byte] = utf16;
            utf16 += to_u32(ch.len_utf16());
            if ch == '\n' {
                line_starts.push(byte + 1);
            }
        }
        utf16_at_byte[source.len()] = utf16;
        Self {
            bom,
            utf16_at_byte,
            line_starts,
        }
    }

    fn position(&self, byte: usize) -> Position {
        let byte = byte + self.bom;
        let line = self.line_starts.partition_point(|&start| start <= byte) - 1;
        let offset = self.utf16_at_byte[byte];
        let line_offset = self.utf16_at_byte[self.line_starts[line]];
        Position {
            line: to_u32(line + 1),
            column: offset - line_offset + 1,
            offset,
            byte: to_u32(byte),
        }
    }

    fn range(&self, span: std::ops::Range<usize>) -> Range {
        Range {
            start: self.position(span.start),
            end: self.position(span.end),
        }
    }
}
