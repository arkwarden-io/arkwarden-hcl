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
    /// 1-based line, as the parser reports it.
    pub line: u32,
    /// 1-based column, as the parser reports it.
    pub column: u32,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for ParseError {}

/// Parses one HCL file.
///
/// A leading UTF-8 byte order mark is accepted, as Terraform accepts it: it counts
/// towards `offset` and `byte` but not towards `column`, so the first token is still
/// at column 1. Limits of the underlying parser: blocks and expressions nested more
/// than 64 deep are rejected, which Terraform's own parser accepts.
pub fn parse(source: &str) -> Result<Document, ParseError> {
    if u32::try_from(source.len()).is_err() {
        return Err(ParseError {
            message: "source larger than 4 GiB".to_owned(),
            line: 1,
            column: 1,
        });
    }
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    let bom = source.len() - text.len();
    let body = hcl_edit::parser::parse_body(text).map_err(|err| {
        let location = err.location();
        ParseError {
            message: err.message().to_owned(),
            line: to_u32(location.line()),
            column: to_u32(location.column()),
        }
    })?;
    let index = LineIndex::new(source, bom);
    let (attributes, blocks) = convert_body(&body, text, &index)?;
    Ok(Document { attributes, blocks })
}

fn convert_body(
    body: &Body,
    text: &str,
    index: &LineIndex,
) -> Result<(Vec<Attribute>, Vec<Block>), ParseError> {
    let mut attributes = Vec::new();
    let mut blocks = Vec::new();
    for structure in body.iter() {
        match structure {
            Structure::Attribute(attr) => {
                let name_span = span_of(&attr.key, "attribute name")?;
                let value_span = span_of(&attr.value, "attribute value")?;
                attributes.push(Attribute {
                    name: attr.key.as_str().to_owned(),
                    expression: text[value_span.clone()].to_owned(),
                    range: index.range(name_span.start..value_span.end),
                    name_range: index.range(name_span),
                    expression_range: index.range(value_span),
                });
            }
            Structure::Block(block) => {
                let type_span = span_of(&block.ident, "block type")?;
                let block_span = span_of(block, "block")?;
                let (attrs, nested) = convert_body(&block.body, text, index)?;
                let mut label_ranges = Vec::new();
                for label in &block.labels {
                    label_ranges.push(index.range(label_span(label)?));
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

fn label_span(label: &BlockLabel) -> Result<std::ops::Range<usize>, ParseError> {
    match label {
        BlockLabel::Ident(ident) => span_of(ident, "block label"),
        BlockLabel::String(string) => span_of(string, "block label"),
    }
}

// hcl-edge sets a span on every node it parses; only nodes built in code lack one,
// and this crate never builds any. If that ever changed, a WebAssembly caller would
// get a trap instead of an error, so report it as a parse error rather than panic.
fn span_of(node: &impl Span, what: &str) -> Result<std::ops::Range<usize>, ParseError> {
    node.span().ok_or_else(|| ParseError {
        message: format!("the parser returned a {what} without a position"),
        line: 1,
        column: 1,
    })
}

// `parse` refuses sources over u32::MAX bytes, so every offset fits.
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
