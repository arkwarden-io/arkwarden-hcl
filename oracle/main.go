// SPDX-License-Identifier: Apache-2.0

// Command oracle prints the structure HashiCorp's own HCL parser (the one
// Terraform uses) finds in each file named on the command line, one JSON line
// per file, in the same shape as `cargo run --example dump`. CI diffs the two
// outputs over real Terraform, hand-written fixtures and mutated copies of both:
// any difference is a file this crate reads differently from Terraform.
//
// Every range is reported as its start and end, each [line, column, offset,
// byte]. The line and the byte come from HashiCorp's parser. The column and the
// offset are worked out here, independently of both parsers, in UTF-16 code
// units (Terraform counts grapheme clusters, which a JavaScript string cannot
// slice on), and the text of every expression is the source between its bytes.
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"sort"
	"unicode/utf8"

	"github.com/hashicorp/hcl/v2"
	"github.com/hashicorp/hcl/v2/hclsyntax"
)

// position is [line, column, offset, byte].
type position [4]int

type span struct {
	Start position `json:"start"`
	End   position `json:"end"`
}

type attribute struct {
	Name            string `json:"name"`
	Expression      string `json:"expression"`
	NameRange       span   `json:"name_range"`
	ExpressionRange span   `json:"expression_range"`
}

type block struct {
	Type        string      `json:"type"`
	Labels      []string    `json:"labels"`
	Range       span        `json:"range"`
	TypeRange   span        `json:"type_range"`
	LabelRanges []span      `json:"label_ranges"`
	Attributes  []attribute `json:"attributes"`
	Blocks      []block     `json:"blocks"`
}

type file struct {
	File       string      `json:"file"`
	Error      bool        `json:"error"`
	Attributes []attribute `json:"attributes"`
	Blocks     []block     `json:"blocks"`
}

// converter turns HashiCorp's ranges into the positions this crate reports.
type converter struct {
	src []byte
	// bom is the length of a leading UTF-8 byte order mark: it counts towards
	// the offset but takes no column, as in Terraform's parser.
	bom int
}

// utf16Len is the length of s in UTF-16 code units.
func utf16Len(s []byte) int {
	n := 0
	for len(s) > 0 {
		r, size := utf8.DecodeRune(s)
		s = s[size:]
		if r >= 0x10000 {
			n += 2
		} else {
			n++
		}
	}
	return n
}

func (c converter) position(pos hcl.Pos) position {
	b := pos.Byte
	lineStart := bytes.LastIndexByte(c.src[:b], '\n') + 1
	if lineStart < c.bom {
		lineStart = c.bom
	}
	return position{pos.Line, utf16Len(c.src[lineStart:b]) + 1, utf16Len(c.src[:b]), b}
}

func (c converter) span(r hcl.Range) span {
	return span{c.position(r.Start), c.position(r.End)}
}

func (c converter) convert(body *hclsyntax.Body) ([]attribute, []block) {
	attrs := []attribute{}
	for _, a := range body.Attributes {
		r := a.Expr.Range()
		attrs = append(attrs, attribute{
			Name:            a.Name,
			Expression:      string(c.src[r.Start.Byte:r.End.Byte]),
			NameRange:       c.span(a.NameRange),
			ExpressionRange: c.span(r),
		})
	}
	sort.Slice(attrs, func(i, j int) bool { return attrs[i].NameRange.Start[3] < attrs[j].NameRange.Start[3] })
	blocks := []block{}
	for _, b := range body.Blocks {
		labels := []span{}
		for _, r := range b.LabelRanges {
			labels = append(labels, c.span(r))
		}
		names := b.Labels
		if names == nil {
			names = []string{}
		}
		a, nested := c.convert(b.Body)
		whole := hcl.Range{Start: b.TypeRange.Start, End: b.CloseBraceRange.End}
		blocks = append(blocks, block{
			Type:        b.Type,
			Labels:      names,
			Range:       c.span(whole),
			TypeRange:   c.span(b.TypeRange),
			LabelRanges: labels,
			Attributes:  a,
			Blocks:      nested,
		})
	}
	return attrs, blocks
}

func main() {
	out := json.NewEncoder(os.Stdout)
	for _, path := range os.Args[1:] {
		src, err := os.ReadFile(path)
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
		f, diags := hclsyntax.ParseConfig(src, path, hcl.InitialPos)
		rec := file{File: path, Attributes: []attribute{}, Blocks: []block{}}
		if diags.HasErrors() {
			rec.Error = true
		} else {
			c := converter{src: src}
			if bytes.HasPrefix(src, []byte("\xef\xbb\xbf")) {
				c.bom = 3
			}
			rec.Attributes, rec.Blocks = c.convert(f.Body.(*hclsyntax.Body))
		}
		if err := out.Encode(rec); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
	}
}
