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
  /** 1-based line, as the parser reports it. */
  line: number;
  /** 1-based column, as the parser reports it. */
  column: number;
  /** The parser's message without the location. */
  reason: string;
}

/** Parses one HCL file. Throws an `HclParseError` when the source is not valid HCL. */
export function parse(source: string): Document;
