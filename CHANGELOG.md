# Changelog

## [0.3.0](https://github.com/ironlark-dev/ironlark-rust/compare/v0.2.1...v0.3.0) - 2026-12-25

### Added

- [**breaking**] a half names its hooks and declarations in its code, and reads the session and the world

## [0.2.1](https://github.com/ironlark-dev/ironlark-rust/compare/v0.2.0...v0.2.1) - 2026-11-28

### Fixed

- a declared name with an empty part reaches no Rust name, and set_id says the id rule

## [0.2.0](https://github.com/ironlark-dev/ironlark-rust/compare/v0.1.0...v0.2.0) - 2026-11-26

### Added

- [**breaking**] update maps the value, and with_borrow_mut works on it in place

### Other

- the answer to a request is not size-bound
- comment-free configs, plain names and the README for the published crate

## v0.1.0

The first public cut: one crate, both halves of a mod, handlers run under
`cargo test` with no game present. Experimental; hard breaking changes ahead.
