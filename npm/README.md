# @arkwarden/hcl-parser

Reads Terraform and OpenTofu files and returns every block and attribute with its exact position in
the source. Written in Rust and compiled to WebAssembly; no dependencies; Node.js 20 or later.

```sh
npm install @arkwarden/hcl-parser
```

```js
const { parse } = require("@arkwarden/hcl-parser");

const source = 'resource "aws_s3_bucket" "logs" {\n  bucket = "logs"\n}\n';
const { blocks } = parse(source);

blocks[0].type;                      // "resource"
blocks[0].labels;                    // ["aws_s3_bucket", "logs"]
blocks[0].attributes[0].expression;  // '"logs"'
blocks[0].range.start.line;          // 1
```

Every range has `start` and `end` positions with `line` and `column` (1-based, `column` in UTF-16
code units), `offset` (UTF-16 code units, so `source.slice(start.offset, end.offset)` returns the
text) and `byte` (UTF-8). Expressions are returned as written and never evaluated. Invalid HCL
throws an `Error` with `line`, `column` and `reason`.

Every change is checked against `hashicorp/hcl`, the parser Terraform itself uses. Versions are
below 1.0: pin the version you test with.

Source, documentation and issues: <https://github.com/arkwarden-io/arkwarden-hcl-parser>.
Licence: Apache-2.0.
