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

test("accepts a byte order mark, as Terraform does, and slices from it", () => {
  const source = '﻿variable "a" {\n  default = 1\n}\n';
  const doc = parse(source);
  const block = doc.blocks[0];
  assert.equal(block.range.start.column, 1);
  assert.equal(block.range.start.offset, 1);
  assert.equal(source.slice(block.range.start.offset, block.range.end.offset), 'variable "a" {\n  default = 1\n}');
});

test("rejects nesting deeper than 64 with a located error, not a trap", () => {
  const source = "a {\n".repeat(100) + "}\n".repeat(100);
  assert.throws(
    () => parse(source),
    (err) => err instanceof Error && typeof err.line === "number" && !/unreachable/.test(err.message),
  );
});

test("is the package a caller installs: imported by name, from CommonJS and ESM", async () => {
  const byName = require("@arkwarden/hcl-parser");
  assert.equal(typeof byName.parse, "function");
  const esm = await import("@arkwarden/hcl-parser");
  assert.equal(typeof esm.parse, "function");
  assert.equal(esm.parse("a = 1\n").attributes[0].expression, "1");
  assert.equal(byName.parse, require("..").parse);
});

test("throws a TypeError that names the problem for anything but a string", () => {
  const cases = [
    [123, /number/],
    [{}, /object/],
    [null, /null/],
    [undefined, /undefined/],
    [["a = 1"], /array/],
    [Buffer.from("a = 1\n"), /Buffer.*toString/],
    [new Uint8Array([97]), /Uint8Array/],
    [new String("a = 1"), /String object/],
    [Symbol("s"), /symbol/],
    [() => "a = 1", /function/],
  ];
  for (const [value, message] of cases) {
    assert.throws(
      () => parse(value),
      (err) => err instanceof TypeError && /parse expects the source as a string/.test(err.message) && message.test(err.message),
      String(typeof value),
    );
  }
  // The module is still usable after misuse.
  assert.equal(parse("a = 1\n").attributes.length, 1);
});

test("accepts every string the types promise, the empty one included", () => {
  assert.deepEqual(parse(""), { attributes: [], blocks: [] });
  assert.equal(parse("a = 1").attributes[0].expression, "1");
  // A lone surrogate is one UTF-16 unit that the parser reads as U+FFFD, so offsets stay aligned.
  const source = 'a = "\ud800" # x\nb = 2\n';
  const doc = parse(source);
  const b = doc.attributes[1];
  assert.equal(source.slice(b.range.start.offset, b.range.end.offset), "b = 2");
});

test("refuses a source over MAX_SOURCE_BYTES with a located error before parsing it", () => {
  const { MAX_SOURCE_BYTES } = require("..");
  assert.equal(MAX_SOURCE_BYTES, 1024 * 1024);
  // A comment of exactly the limit is fine.
  assert.equal(parse(`#${"x".repeat(MAX_SOURCE_BYTES - 2)}\n`).blocks.length, 0);
  const tooLong = `#${"x".repeat(MAX_SOURCE_BYTES)}\n`;
  assert.throws(
    () => parse(tooLong),
    (err) =>
      err instanceof Error &&
      err.line === 1 &&
      err.column === 1 &&
      /over the limit of 1048576 bytes/.test(err.reason) &&
      err.message.startsWith("1:1: "),
  );
  // The limit is in bytes: three-byte characters reach it at a third of the length.
  const wide = `#${"日".repeat(Math.floor(MAX_SOURCE_BYTES / 3) + 1)}\n`;
  assert.ok(wide.length < MAX_SOURCE_BYTES);
  assert.throws(
    () => parse(wide),
    (err) => err instanceof Error && err.line === 1 && /over the limit/.test(err.reason),
  );
  // Still usable afterwards.
  assert.equal(parse("a = 1\n").attributes.length, 1);
});

test("turns a WebAssembly trap into an error that says what to do", () => {
  const glue = require("../dist/arkwarden_hcl_parser.js");
  const original = glue.parse;
  glue.parse = () => {
    throw new WebAssembly.RuntimeError("unreachable");
  };
  try {
    assert.throws(
      () => parse("a = 1\n"),
      (err) =>
        err instanceof Error &&
        !(err instanceof WebAssembly.RuntimeError) &&
        /ran out of memory/.test(err.message) &&
        !/unreachable/.test(err.message) &&
        err.cause instanceof WebAssembly.RuntimeError,
    );
    // An error that is not a trap is passed on as it is.
    const mine = new Error("1:1: mine");
    glue.parse = () => {
      throw mine;
    };
    assert.throws(() => parse("a = 1\n"), (err) => err === mine);
  } finally {
    glue.parse = original;
  }
});

test("positions after astral characters and CRLF line breaks slice back to the text", () => {
  const source = 'a = "😀😀" # 😀\r\nb = <<-EOT\r\n  😀\r\n  EOT\r\nc = "é"\r\n';
  const doc = parse(source);
  const [a, b, c] = doc.attributes;
  // The emoji count two UTF-16 units, so the value of `a` is 6 units wide.
  assert.equal(a.expression_range.start.column, 5);
  assert.equal(a.expression_range.end.column, 11);
  assert.equal(source.slice(a.expression_range.start.offset, a.expression_range.end.offset), '"😀😀"');
  assert.equal(b.name_range.start.line, 2);
  assert.equal(
    source.slice(b.expression_range.start.offset, b.expression_range.end.offset),
    "<<-EOT\r\n  😀\r\n  EOT",
  );
  assert.equal(b.expression_range.end.line, 4);
  assert.equal(c.name_range.start.line, 5);
  assert.equal(source.slice(c.range.start.offset, c.range.end.offset), 'c = "é"');
});

test("reports an error's column in UTF-16 code units and where the problem starts", () => {
  assert.throws(
    () => parse('a = "😀" @\n'),
    (err) => err.line === 1 && err.column === 10,
  );
  assert.throws(
    () => parse('a = 1\nb = {\n  x = 1\n'),
    (err) => err.line === 2 && err.column === 5 && /unclosed/.test(err.reason),
  );
  assert.throws(
    () => parse('x = "one\ntwo"\n'),
    (err) => err.line === 1 && err.column === 9 && /line break/.test(err.reason),
  );
});
