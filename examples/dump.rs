// SPDX-License-Identifier: Apache-2.0

//! Prints the structure this crate finds in each file named on the command line,
//! one JSON line per file, in the same shape as the Go program in `oracle/`, which
//! uses HashiCorp's own parser. CI diffs the two over real Terraform, hand-written
//! fixtures and mutated copies of both.

use arkwarden_hcl_parser::{Attribute, Block, Position, Range};
use serde_json::{Value, json};

fn position(p: &Position) -> Value {
    json!([p.line, p.column, p.offset, p.byte])
}

fn span(r: &Range) -> Value {
    json!({"start": position(&r.start), "end": position(&r.end)})
}

fn attributes(attrs: &[Attribute]) -> Value {
    attrs
        .iter()
        .map(|a| {
            json!({
                "name": a.name,
                "expression": a.expression,
                "name_range": span(&a.name_range),
                "expression_range": span(&a.expression_range),
            })
        })
        .collect()
}

fn blocks(list: &[Block]) -> Value {
    list.iter()
        .map(|b| {
            json!({
                "type": b.kind,
                "labels": b.labels,
                "range": span(&b.range),
                "type_range": span(&b.type_range),
                "label_ranges": b.label_ranges.iter().map(span).collect::<Vec<_>>(),
                "attributes": attributes(&b.attributes),
                "blocks": blocks(&b.blocks),
            })
        })
        .collect()
}

fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        // A file that is not UTF-8 is a file both parsers reject.
        let parsed = String::from_utf8(bytes)
            .map_err(|e| e.to_string())
            .and_then(|source| arkwarden_hcl_parser::parse(&source).map_err(|e| e.to_string()));
        let record = match parsed {
            Ok(doc) => json!({
                "file": path,
                "error": false,
                "attributes": attributes(&doc.attributes),
                "blocks": blocks(&doc.blocks),
            }),
            // `reason` is not in the oracle's output: the script that compares the
            // two drops it, after using it to set aside the known limits of `hcl-edit`.
            Err(reason) => json!({
                "file": path,
                "error": true,
                "reason": reason,
                "attributes": [],
                "blocks": [],
            }),
        };
        println!("{record}");
    }
}
