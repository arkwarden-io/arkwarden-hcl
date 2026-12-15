// SPDX-License-Identifier: Apache-2.0

//! Prints the structure this crate finds in each file named on the command line,
//! one JSON line per file, in the same shape as the Go program in `oracle/`, which
//! uses HashiCorp's own parser. CI diffs the two over real Terraform.

use arkwarden_hcl_parser::{Attribute, Block, Range};
use serde_json::{Value, json};

fn bytes(r: &Range) -> Value {
    json!([r.start.byte, r.end.byte])
}

fn attributes(attrs: &[Attribute]) -> Value {
    attrs
        .iter()
        .map(|a| {
            json!({
                "name": a.name,
                "name_bytes": bytes(&a.name_range),
                "expression_bytes": bytes(&a.expression_range),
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
                "bytes": bytes(&b.range),
                "label_bytes": b.label_ranges.iter().map(bytes).collect::<Vec<_>>(),
                "attributes": attributes(&b.attributes),
                "blocks": blocks(&b.blocks),
            })
        })
        .collect()
}

fn main() {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let record = match arkwarden_hcl_parser::parse(&source) {
            Ok(doc) => json!({
                "file": path,
                "error": false,
                "attributes": attributes(&doc.attributes),
                "blocks": blocks(&doc.blocks),
            }),
            Err(_) => json!({"file": path, "error": true, "attributes": [], "blocks": []}),
        };
        println!("{record}");
    }
}
