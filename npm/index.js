// SPDX-License-Identifier: Apache-2.0
"use strict";

// The WebAssembly module and its glue, built by scripts/build-npm.sh. The glue is
// only ever called through this file, which checks what it is given: the glue
// itself traps, with a message that says nothing about the cause, on a value that
// is not a string.
const wasm = require("./dist/arkwarden_hcl_parser.js");

// The largest source `parse` reads, in bytes: the same limit as the Rust crate's.
const MAX_SOURCE_BYTES = wasm.max_source_bytes();

function describe(value) {
  if (value === null) return "null";
  if (Array.isArray(value)) return "an array";
  if (typeof value === "string") return "a string";
  if (value instanceof String) return "a String object";
  if (typeof value === "object") {
    if (typeof Buffer !== "undefined" && Buffer.isBuffer(value)) {
      return "a Buffer (decode it first, with buffer.toString('utf8') or fs.readFileSync(path, 'utf8'))";
    }
    const name = Object.getPrototypeOf(value)?.constructor?.name;
    if (ArrayBuffer.isView(value) || value instanceof ArrayBuffer) {
      return `${name} (decode it first, with new TextDecoder().decode(bytes))`;
    }
    return name && name !== "Object" ? `an object (${name})` : "an object";
  }
  return typeof value === "undefined" ? "undefined" : `a ${typeof value}`;
}

// An error shaped like the ones the module throws for invalid HCL.
function located(reason) {
  const error = new Error(`1:1: ${reason}`);
  error.line = 1;
  error.column = 1;
  error.reason = reason;
  return error;
}

/**
 * Parses one HCL file. See index.d.ts.
 *
 * @param {string} source
 */
function parse(source) {
  if (typeof source !== "string") {
    throw new TypeError(`parse expects the source as a string, not ${describe(source)}`);
  }
  // A string of N UTF-16 units is at least N bytes in UTF-8, so this much is over the
  // limit whatever it holds, and it is refused before it is copied into the module.
  if (source.length > MAX_SOURCE_BYTES) {
    throw located(
      `the source is ${source.length} UTF-16 code units, over the limit of ${MAX_SOURCE_BYTES} bytes`,
    );
  }
  try {
    return wasm.parse(source);
  } catch (error) {
    // The module traps when it cannot get memory, and on a bug in it; either way
    // the cause is not in the message.
    if (error instanceof WebAssembly.RuntimeError) {
      throw new Error(
        "the HCL parser ran out of memory or failed inside WebAssembly: parse a smaller " +
          `source (at most ${MAX_SOURCE_BYTES} bytes) or run it where more memory is available`,
        { cause: error },
      );
    }
    throw error;
  }
}

module.exports = { parse, MAX_SOURCE_BYTES };
