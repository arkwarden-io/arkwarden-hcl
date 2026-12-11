// SPDX-License-Identifier: Apache-2.0

use arkwarden_hcl::parse;

const SOURCE: &str = r#"# leading comment
locals {
  région = "été" # a comment after
}

resource "aws_s3_bucket" "logs" {
  bucket = "${local.name}-logs"
  tags = {
    Name = "logs"
  }

  lifecycle {
    prevent_destroy = true
  }
}

module network {
  source = "./network"
  policy = <<-EOT
    { "a": "}" }
  EOT
}
"#;

fn slice(source: &str, start: u32, end: u32) -> String {
    let units: Vec<u16> = source.encode_utf16().collect();
    String::from_utf16(&units[start as usize..end as usize]).unwrap()
}

#[test]
fn blocks_labels_and_nesting() {
    let doc = parse(SOURCE).unwrap();
    let kinds: Vec<_> = doc
        .blocks
        .iter()
        .map(|b| (b.kind.as_str(), b.labels.clone()))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("locals", vec![]),
            (
                "resource",
                vec!["aws_s3_bucket".to_owned(), "logs".to_owned()]
            ),
            ("module", vec!["network".to_owned()]),
        ]
    );
    let bucket = &doc.blocks[1];
    let names: Vec<_> = bucket.attributes.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["bucket", "tags"]);
    assert_eq!(bucket.blocks.len(), 1);
    assert_eq!(bucket.blocks[0].kind, "lifecycle");
    assert_eq!(bucket.blocks[0].attributes[0].expression, "true");
}

#[test]
fn expressions_are_source_text() {
    let doc = parse(SOURCE).unwrap();
    let bucket = &doc.blocks[1];
    assert_eq!(bucket.attributes[0].expression, r#""${local.name}-logs""#);
    assert_eq!(
        bucket.attributes[1].expression,
        "{\n    Name = \"logs\"\n  }"
    );
    // A brace inside a heredoc does not end the block.
    let module = &doc.blocks[2];
    assert_eq!(module.attributes.len(), 2);
    assert!(module.attributes[1].expression.starts_with("<<-EOT"));
}

#[test]
fn positions_are_lines_and_utf16_offsets() {
    let doc = parse(SOURCE).unwrap();
    let locals = &doc.blocks[0];
    assert_eq!(locals.range.start.line, 2);
    assert_eq!(locals.range.start.column, 1);
    assert_eq!(locals.range.end.line, 4);

    let attr = &locals.attributes[0];
    assert_eq!(attr.name, "région");
    assert_eq!(attr.name_range.start.line, 3);
    assert_eq!(attr.name_range.start.column, 3);
    // Columns count UTF-16 units: "région = " is 9 units, so the value starts at 12.
    assert_eq!(attr.expression_range.start.column, 12);
    let r = attr.expression_range;
    assert_eq!(slice(SOURCE, r.start.offset, r.end.offset), "\"été\"");
    assert_eq!(
        &SOURCE[r.start.byte as usize..r.end.byte as usize],
        "\"été\""
    );

    let bucket = &doc.blocks[1];
    assert_eq!(bucket.range.start.line, 6);
    assert_eq!(bucket.range.end.line, 15);
    let whole = slice(SOURCE, bucket.range.start.offset, bucket.range.end.offset);
    assert!(whole.starts_with("resource \"aws_s3_bucket\" \"logs\" {"));
    assert!(whole.ends_with('}'));
    let label = bucket.label_ranges[1];
    assert_eq!(
        slice(SOURCE, label.start.offset, label.end.offset),
        "\"logs\""
    );
    assert_eq!(bucket.blocks[0].range.start.line, 12);
}

#[test]
fn top_level_attributes() {
    let doc = parse("a = 1\nb = [1, 2]\n").unwrap();
    assert!(doc.blocks.is_empty());
    let pairs: Vec<_> = doc
        .attributes
        .iter()
        .map(|a| (a.name.as_str(), a.expression.as_str()))
        .collect();
    assert_eq!(pairs, [("a", "1"), ("b", "[1, 2]")]);
}

#[test]
fn errors_carry_a_location() {
    let err = parse("resource \"a\" \"b\" {\n  x = \n}\n").unwrap_err();
    assert!(err.line >= 2, "{err}");
    assert!(!err.message.is_empty());
}

#[test]
fn empty_source() {
    let doc = parse("").unwrap();
    assert!(doc.attributes.is_empty() && doc.blocks.is_empty());
}

#[test]
fn serialises_with_type_key() {
    let doc = parse("terraform {}\n").unwrap();
    let json = serde_json::to_value(&doc).unwrap();
    assert_eq!(json["blocks"][0]["type"], "terraform");
}
