// SPDX-License-Identifier: Apache-2.0

// Command mutate writes broken copies of Terraform files, for the differential
// test: a file made invalid by one to three small random edits (an inserted quote,
// brace, line break, carriage return or dot, a deleted character, a duplicated or
// swapped line, a truncation) is one this crate and HashiCorp's parser must agree
// on, whether both accept it or both reject it. The edits are drawn from a seeded
// generator, so a failure can be reproduced from the seed and the file number.
//
//	mutate -seed 1 -count 3000 -out DIR FILE.tf...
package main

import (
	"flag"
	"fmt"
	"math/rand/v2"
	"os"
	"path/filepath"
	"strings"
	"unicode/utf8"
)

// tokens are the strings the edits insert: the characters that open, close or
// break strings, comments, heredocs, templates and traversals.
var tokens = []string{
	`"`, `{`, `}`, `(`, `)`, `[`, `]`, `$`, `${`, `%{`, `$${`, `\`, `\"`, `#`, `//`, `/*`, `*/`,
	"\n", "\r", "\r\n", " ", "\t", ".", "..", "...", ".0", ".1.2", "0", "1e5", "-", "=", ",", ":", "?",
	"<<EOT\n", "<<-EOT\n", "EOT", "\nEOT\n", "\n  EOT\n", "é", "😀", "\U000000a0", "\x00", "\U0000feff",
}

func edit(r *rand.Rand, s string) string {
	if s == "" {
		return s
	}
	// Edits land on character boundaries so the file stays valid UTF-8.
	at := func() int {
		i := r.IntN(len(s) + 1)
		for i < len(s) && !utf8.RuneStart(s[i]) {
			i++
		}
		return i
	}
	switch r.IntN(6) {
	case 0, 1, 2:
		i := at()
		return s[:i] + tokens[r.IntN(len(tokens))] + s[i:]
	case 3:
		i := at()
		if i == len(s) {
			return s
		}
		_, size := utf8.DecodeRuneInString(s[i:])
		return s[:i] + s[i+size:]
	case 4:
		lines := strings.SplitAfter(s, "\n")
		i := r.IntN(len(lines))
		if r.IntN(2) == 0 {
			lines = append(lines[:i+1], lines[i:]...)
		} else if j := r.IntN(len(lines)); j != i {
			lines[i], lines[j] = lines[j], lines[i]
		}
		return strings.Join(lines, "")
	default:
		return s[:at()]
	}
}

func main() {
	seed := flag.Uint64("seed", 1, "seed of the random generator")
	count := flag.Int("count", 1000, "number of files to write")
	out := flag.String("out", "", "directory to write to")
	flag.Parse()
	if *out == "" || flag.NArg() == 0 {
		fmt.Fprintln(os.Stderr, "usage: mutate -seed N -count N -out DIR FILE.tf...")
		os.Exit(2)
	}
	var inputs []string
	for _, path := range flag.Args() {
		src, err := os.ReadFile(path)
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
		// Only valid UTF-8 is mutated: a file that is not UTF-8 is the same case
		// for both parsers whatever the edit.
		if utf8.Valid(src) {
			inputs = append(inputs, string(src))
		}
	}
	if len(inputs) == 0 {
		fmt.Fprintln(os.Stderr, "no input files")
		os.Exit(2)
	}
	if err := os.MkdirAll(*out, 0o755); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(2)
	}
	r := rand.New(rand.NewPCG(*seed, 0x41726b57617264))
	for n := 0; n < *count; n++ {
		s := inputs[r.IntN(len(inputs))]
		for edits := 1 + r.IntN(3); edits > 0; edits-- {
			s = edit(r, s)
		}
		name := filepath.Join(*out, fmt.Sprintf("m%05d.tf", n))
		if err := os.WriteFile(name, []byte(s), 0o644); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
	}
}
