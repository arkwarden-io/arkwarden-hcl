// SPDX-License-Identifier: Apache-2.0

/** A position in the source. */
export interface Position {
  /** 1-based line. */
  line: number;
  /** 1-based column, in UTF-16 code units. */
  column: number;
  /** Offset from the start of the source, in UTF-16 code units: `source.slice(start.offset, end.offset)`. */
  offset: number;
  /** Offset from the start of the source, in UTF-8 bytes. */
  byte: number;
}

/** A range of the source, `start` inclusive and `end` exclusive. */
export interface Range {
  start: Position;
  end: Position;
}

/** An attribute, `name = expression`. */
export interface Attribute {
  name: string;
  /** The expression's source text, exactly as written. Nothing is evaluated. */
  expression: string;
  /** From the name to the end of the expression. */
  range: Range;
  name_range: Range;
  expression_range: Range;
}

/** A block, `type "label" ... { body }`. */
export interface Block {
  /** The block type, such as `resource`, `module` or `lifecycle`. */
  type: string;
  /** The labels, unquoted. */
  labels: string[];
  /** From the type to the closing brace. */
  range: Range;
  type_range: Range;
  /** Each label as written, quotes included. */
  label_ranges: Range[];
  attributes: Attribute[];
  blocks: Block[];
}

/** One parsed file: its top-level attributes and blocks, in source order. */
export interface Document {
  attributes: Attribute[];
  blocks: Block[];
}

/** Thrown by `parse` when the source is not valid HCL. */
export interface HclParseError extends Error {
  /** 1-based line of the error. */
  line: number;
  /** 1-based column of the error, in UTF-16 code units, as in `Position`. */
  column: number;
  /** The parser's message without the location. */
  reason: string;
}

/**
 * The largest source `parse` reads, in bytes: 1 MiB. A larger one is an error, so that a
 * hostile or generated file cannot use all the memory of the process.
 */
export const MAX_SOURCE_BYTES: number;

/**
 * Parses one HCL file in the native syntax (`.tf`, `.tofu`; not `.tf.json`).
 *
 * Throws an `HclParseError` when the source is not valid HCL, or is over `MAX_SOURCE_BYTES`, a
 * `TypeError` when `source` is not a string (decode a Buffer first), and an `Error` when the
 * WebAssembly module runs out of memory. It is synchronous: a source of nothing but empty blocks
 * takes a couple of seconds per megabyte and the result holds up to about 600 times its size in memory, so
 * parse untrusted sources in a worker.
 */
export function parse(source: string): Document;
