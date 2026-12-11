// SPDX-License-Identifier: Apache-2.0

// Command oracle prints the structure HashiCorp's own HCL parser (the one
// Terraform uses) finds in each file named on the command line, one JSON line
// per file, in the same shape as `cargo run --example dump`. CI diffs the two
// outputs over a corpus of real Terraform: any difference is a file this
// crate reads differently from Terraform.
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"sort"

	"github.com/hashicorp/hcl/v2"
	"github.com/hashicorp/hcl/v2/hclsyntax"
)

type span [2]int

type attribute struct {
	Name       string `json:"name"`
	Name_      span   `json:"name_bytes"`
	Expression span   `json:"expression_bytes"`
}

type block struct {
	Type       string      `json:"type"`
	Labels     []string    `json:"labels"`
	Range      span        `json:"bytes"`
	Labels_    []span      `json:"label_bytes"`
	Attributes []attribute `json:"attributes"`
	Blocks     []block     `json:"blocks"`
}

type file struct {
	File       string      `json:"file"`
	Error      bool        `json:"error"`
	Attributes []attribute `json:"attributes"`
	Blocks     []block     `json:"blocks"`
}

func bytes(r hcl.Range) span { return span{r.Start.Byte, r.End.Byte} }

func convert(body *hclsyntax.Body) ([]attribute, []block) {
	attrs := []attribute{}
	for _, a := range body.Attributes {
		attrs = append(attrs, attribute{Name: a.Name, Name_: bytes(a.NameRange), Expression: bytes(a.Expr.Range())})
	}
	sort.Slice(attrs, func(i, j int) bool { return attrs[i].Name_[0] < attrs[j].Name_[0] })
	blocks := []block{}
	for _, b := range body.Blocks {
		labels := []span{}
		for _, r := range b.LabelRanges {
			labels = append(labels, bytes(r))
		}
		names := b.Labels
		if names == nil {
			names = []string{}
		}
		a, nested := convert(b.Body)
		blocks = append(blocks, block{
			Type:       b.Type,
			Labels:     names,
			Range:      span{b.TypeRange.Start.Byte, b.CloseBraceRange.End.Byte},
			Labels_:    labels,
			Attributes: a,
			Blocks:     nested,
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
			rec.Attributes, rec.Blocks = convert(f.Body.(*hclsyntax.Body))
		}
		if err := out.Encode(rec); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
	}
}
