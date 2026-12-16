# Changelog

## [0.1.2](https://github.com/arkwarden-io/arkwarden-hcl-parser/compare/v0.1.1...v0.1.2) (2026-12-16)


### Bug Fixes

* read HCL the way Terraform does, refuse oversized sources and check every position against Terraform ([#10](https://github.com/arkwarden-io/arkwarden-hcl-parser/issues/10)) ([9e9adce](https://github.com/arkwarden-io/arkwarden-hcl-parser/commit/9e9adcedee3441f57ad087ef53fd628abb5dbc76629116b2d6c3e20a8ad71887))

## [0.1.1](https://github.com/arkwarden-io/arkwarden-hcl-parser/compare/v0.1.0...v0.1.1) (2026-12-15)


### Documentation

* rewrite the README around what the parser does and how to install it ([#6](https://github.com/arkwarden-io/arkwarden-hcl-parser/issues/6)) ([3030925](https://github.com/arkwarden-io/arkwarden-hcl-parser/commit/30309255f9910fc3f914ee0027bac9533d5e4e5751b69b8c9bd05406f12c8ffb))

## 0.1.0 (2026-12-15)


### Features

* parse HCL into blocks and attributes with exact source positions, for Rust and as a WASM npm package ([#1](https://github.com/arkwarden-io/arkwarden-hcl/issues/1)) ([b70caad](https://github.com/arkwarden-io/arkwarden-hcl/commit/b70caadb254c03289f2a8bfb215e501e41b97479d83c27b325ecd4c0cc7c1cb2))


### Bug Fixes

* **parse:** accept a byte order mark and return errors instead of panicking ([#3](https://github.com/arkwarden-io/arkwarden-hcl/issues/3)) ([3c13e73](https://github.com/arkwarden-io/arkwarden-hcl/commit/3c13e734e93928d286c06f0fe18f580942010aaee5b178656c97b2722f26febd))


### Build & Dependencies

* rename to arkwarden-hcl-parser and publish it to npm through release-please ([#4](https://github.com/arkwarden-io/arkwarden-hcl/issues/4)) ([884bfbf](https://github.com/arkwarden-io/arkwarden-hcl/commit/884bfbf3760376613b8d95bb5fba9f4714bbaedb96cfda1a5fcc0adabeb2789c))
