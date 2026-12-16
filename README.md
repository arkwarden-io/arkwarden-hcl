# ArkWarden HCL Parser

[![Licence: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue.svg)](LICENSE)
[![CI](https://github.com/arkwarden-io/arkwarden-hcl-parser/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/arkwarden-io/arkwarden-hcl-parser/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/@arkwarden/hcl-parser.svg)](https://www.npmjs.com/package/@arkwarden/hcl-parser)

**Reads Terraform and OpenTofu files and returns every block and attribute with its exact position
in the source.** Written in Rust, compiled to WebAssembly, and published to npm as
`@arkwarden/hcl-parser`.

A tool that reports a problem in Terraform, or draws it, is only useful if it points at the right
line. This parser reads a file the way Terraform does and returns plain data: blocks, their labels,
attributes and the source text of each expression, each with its range. It never evaluates
anything. It wraps [`hcl-edit`](https://crates.io/crates/hcl-edit), which follows the HCL native
syntax specification, and every change is checked against Terraform's own parser (below).

## Install

```sh
npm install @arkwarden/hcl-parser
```

It runs on Node.js 20 or later and has no dependencies. Each release on npm carries a provenance
statement that links it to the commit and workflow that built it. Versions are below 1.0: pin the
version you test with.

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

`parse` is synchronous and refuses a source over 1 MiB (`MAX_SOURCE_BYTES`, also exported) with a
parse error before it reads it. A real Terraform file is a few tens of kilobytes. A file of nothing
but empty blocks takes about two seconds and 450 MB at the limit as a JavaScript object, and the
cost grows faster than the size beyond it, so cap the size you accept and parse untrusted sources in
a worker with its own memory limit. The module keeps the memory it has grown to for as long as the
process runs. If WebAssembly runs out of memory all the same, `parse` throws an `Error` that says
so.

A leading UTF-8 byte order mark is accepted, as in Terraform: it counts towards `offset` and `byte`
but not towards `column`.

The source is read as Terraform reads it: a line break inside a quoted string or label, a carriage
return that does not start a line break, a heredoc whose end marker has no line break after it, a
dot followed by a line break and `x.0.1` (Terraform reads `0.1` as a number) are errors, and a
heredoc ends where Terraform ends it. The parser underneath is stricter than Terraform's in a few
places, and a file that depends on one throws a normal parse error although Terraform reads it:
blocks or expressions nested more than 64 levels deep, more than 128 chained binary operators, an
object that repeats a key, a number such as `1e99999` that is out of range, and a legacy index
written with an exponent or leading zeros (`x.1e5`, `x.007`).

Only the native syntax is read: Terraform and OpenTofu files ending in `.tf` or `.tofu`.
JSON-syntax files (`.tf.json`) are not supported and throw a parse error that says so, so filter
files by extension before calling `parse`.

## Use from Rust

The crate is not on crates.io. Depend on a release tag:

```toml
[dependencies]
arkwarden-hcl-parser = { git = "https://github.com/arkwarden-io/arkwarden-hcl-parser", tag = "v0.1.0" }
```

```rust
let doc = arkwarden_hcl_parser::parse(source)?;
for block in &doc.blocks {
    println!("{} {:?} at line {}", block.kind, block.labels, block.range.start.line);
}
```

## Checked against Terraform's parser

`oracle/` is a small Go program that parses with [`hashicorp/hcl`](https://github.com/hashicorp/hcl),
the parser Terraform itself uses. `scripts/differential.sh DIR...` parses every `.tf` file under the
given directories with both and fails on any difference in which files are valid, in block types,
labels, attribute names and expression text, or in the line, column, offset and byte of the start
and end of each of them. The oracle works out columns and offsets itself, in UTF-16 code units, so a
position bug here shows up. CI runs it over the Terraform in ArkWarden Refactor, Import, Runbooks
and Diagram (over 1,000 files) and over the hand-written cases in `tests/fixtures/`: `valid/` holds
files Terraform accepts (byte order mark, CRLF, astral characters, heredocs, escaped labels,
templates) and `invalid/` holds files it rejects. `scripts/mutational.sh` repeats the comparison over
randomly broken copies of the same files.

## Building

See [CONTRIBUTING.md](CONTRIBUTING.md). `scripts/build-npm.sh` builds the WebAssembly module and
its Node.js glue into `npm/dist`. The module is about 300 KB.

## Licence

[Apache-2.0](LICENSE). `hcl-edit` is MIT or Apache-2.0.

## Trade marks

ArkWarden™ is a trade mark of ArkWarden Ltd. Terraform is a trademark of HashiCorp, Inc. OpenTofu is a trademark of The Linux Foundation. Other names are trademarks of their owners. ArkWarden is not affiliated with, endorsed by or sponsored by any of them; their names are used only to say what the software works with.
