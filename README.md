# ArkWarden HCL Parser

**An HCL parser for Terraform and OpenTofu files that returns every block and attribute with its
exact position in the source. It is written in Rust and compiled to WebAssembly for JavaScript.**

ArkWarden Refactor and ArkWarden Diagram read Terraform to find problems and to draw it. A finding
is only useful if it points at the right line, so both need a parser that reads a file the way
Terraform does. This crate wraps [`hcl-edit`](https://crates.io/crates/hcl-edit), which follows the
HCL native syntax specification, and returns plain data: blocks, their labels, attributes and the
source text of each expression, each with a range.

> **Status: early (below 1.0).** The parser and its JavaScript package work, and they read every
> Terraform file in the public ArkWarden repositories exactly as Terraform does (see below).
> Refactor and Diagram move onto it next. Releases are published to npm as `@arkwarden/hcl-parser`,
> with provenance; the Rust crate is not published to crates.io.

## Use from JavaScript

```js
const { parse } = require("@arkwarden/hcl-parser");

const source = 'resource "aws_s3_bucket" "logs" {\n  bucket = "logs"\n}\n';
const { blocks } = parse(source);

blocks[0].type;                      // "resource"
blocks[0].labels;                    // ["aws_s3_bucket", "logs"]
blocks[0].attributes[0].expression;  // '"logs"'
blocks[0].range.start.line;          // 1
```

Every range has `start` and `end` positions. A position gives:

- `line` and `column`, both 1-based, with `column` counted in UTF-16 code units;
- `offset`, in UTF-16 code units, so `source.slice(range.start.offset, range.end.offset)` returns
  the text;
- `byte`, the UTF-8 byte offset.

Expressions are returned as written and are never evaluated. Invalid HCL throws an `Error` with
`line`, `column` and `reason`. The types are in [`npm/index.d.ts`](npm/index.d.ts).

A leading UTF-8 byte order mark is accepted, as in Terraform: it counts towards `offset` and `byte`
but not towards `column`. One known difference remains: the parser underneath rejects blocks or
expressions nested more than 64 levels deep, which Terraform's parser accepts. Such a file throws a
normal parse error.

## Use from Rust

```rust
let doc = arkwarden_hcl_parser::parse(source)?;
for block in &doc.blocks {
    println!("{} {:?} at line {}", block.kind, block.labels, block.range.start.line);
}
```

## Checked against Terraform's parser

`oracle/` is a small Go program that parses with [`hashicorp/hcl`](https://github.com/hashicorp/hcl),
the parser Terraform itself uses. `scripts/differential.sh DIR...` parses every `.tf` file under the
given directories with both and fails on any difference in block types, labels, attribute names or
the byte range of any of them, and on any file only one of them rejects. CI runs it over the
Terraform in ArkWarden Refactor, Import, Runbooks and Diagram (over 1,000 files) and over the
hand-written cases in `tests/fixtures/`, such as a file with a byte order mark.

## Building

See [CONTRIBUTING.md](CONTRIBUTING.md). `scripts/build-npm.sh` builds the WebAssembly module and
its Node.js glue into `npm/dist`. The module is about 280 KB.

## Licence

[Apache-2.0](LICENSE). `hcl-edit` is MIT or Apache-2.0.
