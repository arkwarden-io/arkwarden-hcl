// SPDX-License-Identifier: Apache-2.0
"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { parse } = require("..");

test("parses blocks with positions a JavaScript string can slice", () => {
  const source = 'locals {\n  é = "ü"\n}\n\nresource "aws_s3_bucket" "logs" {\n  bucket = "x"\n}\n';
  const doc = parse(source);
  assert.deepEqual(
    doc.blocks.map((b) => [b.type, b.labels]),
    [
      ["locals", []],
      ["resource", ["aws_s3_bucket", "logs"]],
    ],
  );
  const attr = doc.blocks[0].attributes[0];
  assert.equal(attr.name, "é");
  assert.equal(source.slice(attr.expression_range.start.offset, attr.expression_range.end.offset), '"ü"');
  const bucket = doc.blocks[1];
  assert.equal(bucket.range.start.line, 5);
  assert.ok(source.slice(bucket.range.start.offset, bucket.range.end.offset).endsWith("}"));
});

test("throws with a location on invalid HCL", () => {
  assert.throws(
    () => parse('resource "a" "b" {\n  x = \n}\n'),
    (err) => err instanceof Error && typeof err.line === "number" && err.line >= 2 && err.reason.length > 0,
  );
});
