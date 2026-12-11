<!--
Thanks for contributing. Keep the diff scoped to one concern. See CONTRIBUTING.md.
-->

## What and why

<!-- What does this change, and why? For a parsing change, include the HCL that shows it. -->

## Checklist

- [ ] The title is a [Conventional Commit](https://www.conventionalcommits.org/) (`fix(parse): ...`).
- [ ] A test shows the change, in `tests/` (Rust) or `npm/test/` (JavaScript).
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `scripts/build-npm.sh && (cd npm && npm test)` pass.
- [ ] I have read and signed the [CLA](../CLA.md) (the CLA Assistant check prompts on the first PR).
