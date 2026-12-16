# Contributing to ArkWarden HCL Parser

By participating in this project you agree to abide by the [Code of Conduct](CODE_OF_CONDUCT.md).

## The most useful contribution: a file we read wrong

If this parser reads a Terraform file differently from Terraform, open an issue with the smallest
HCL that shows it, what this parser returns and what `terraform validate` (or `hashicorp/hcl`) does.
Terraform's own parser is the authority.

## Contributor License Agreement (required)

All contributions are accepted under the [Contributor License Agreement](CLA.md). Signing is
automated by the **CLA Assistant** workflow: on your first pull request, comment

> I have read the CLA Document and I hereby sign the CLA

once, and it covers all your future pull requests.

## Development setup

Rust is pinned in [`rust-toolchain.toml`](rust-toolchain.toml); rustup installs it, with the
`wasm32-unknown-unknown` target, on the first `cargo` command. The npm package also needs Node 24
and `wasm-bindgen-cli` at the version `Cargo.toml` pins for `wasm-bindgen`:

```sh
cargo install --locked wasm-bindgen-cli --version 0.2.130
```

Before opening a pull request:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
scripts/build-npm.sh && (cd npm && npm test)
```

A parsing change should also keep `scripts/differential.sh` clean over `tests/fixtures` and real
Terraform, and `scripts/mutational.sh` clean over randomly broken copies of them (both need Go and
jq): they compare this parser with HashiCorp's own, file by file, down to the line, column, offset
and expression text of every block and attribute. Add the smallest file that shows a difference to
`tests/fixtures/valid` (Terraform accepts it) or `tests/fixtures/invalid` (it rejects it).

Use a [Conventional Commits](https://www.conventionalcommits.org) title, for example
`fix(parse): keep the range of a block whose closing brace ends the file`.

## Pinning GitHub Actions

Pin every third-party action to a full commit SHA with a version comment
(`uses: actions/checkout@<sha> # v7.0.1`). CI runs pinact and zizmor over the workflows.

## Reporting security issues

Don't open a public issue. Follow [SECURITY.md](SECURITY.md).
