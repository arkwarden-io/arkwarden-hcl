// SPDX-License-Identifier: Apache-2.0
"use strict";

// The WebAssembly module and its glue, built by scripts/build-npm.sh. The glue is
// only ever called through this file, which checks what it is given: the glue
// itself traps, with a message that says nothing about the cause, on a value that
// is not a string.
const wasm = require("./dist/arkwarden_hcl_parser.js");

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

/**
 * Parses one HCL file. See index.d.ts.
 *
 * @param {string} source
 */
function parse(source) {
  if (typeof source !== "string") {
    throw new TypeError(`parse expects the source as a string, not ${describe(source)}`);
  }
  return wasm.parse(source);
}

module.exports = { parse };
