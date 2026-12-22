# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.3](https://github.com/dhable/merge-rs/compare/v0.5.2...v0.5.3) - 2026-12-22

### Added

- generate `MergeMut` for enums

### Other

- additional enum test cases

## [0.5.2](https://github.com/dhable/merge-rs/compare/v0.5.1...v0.5.2) - 2026-12-18

### Added

- generate Merge impl for enums
- parse enum and struct targets

### Other

- parsed metadata structs

## [0.5.1](https://github.com/dhable/merge-rs/compare/v0.5.0...v0.5.1) - 2026-12-09

### Added

- support types with generics

### Fixed

- drop mut borrow

## [0.5.0](https://github.com/dhable/merge-rs/compare/v0.4.2...v0.5.0) - 2026-12-04

### Added

- [**breaking**] deny use of skip and strategy

### Fixed

- use member span for merge calls

### Other

- remove double documentation link
- remove explicit version
- split up test files
- unimported usage

## [0.4.2](https://github.com/dhable/merge-rs/compare/v0.4.1...v0.4.2) - 2026-12-03

### Added

- expose type mismatch for strategy functions

### Fixed

- MergeMut accepted Merge strategy functions
- use strategy function result in MergeMut

### Other

- streamline implementation

## [0.4.1](https://github.com/dhable/merge-rs/compare/v0.4.0...v0.4.1) - 2026-11-30

### Other

- migrate to cargo deny
- enhance release gha
- update gha step modules
- drop use of darling

## [0.4.0](https://github.com/dhable/merge-rs/compare/v0.3.0...v0.4.0) - 2023-11-20

### Added

- Replace the declarative macros with `Merge` and `MergeMut` derive macros, published in the new `merge-rs-derive` crate.

### Fixed

- Restore the `Option` and `Result` implementations.
- Fix packaging so the derive crate is included.

## [0.3.0](https://github.com/dhable/merge-rs/compare/v0.2.0...v0.3.0) - 2023-04-21

### Added

- Implement merge for `HashMap` and `BTreeMap`.

### Fixed

- Emit a warning if the result of `merge` is not used.

## [0.2.0](https://github.com/dhable/merge-rs/releases/tag/v0.2.0) - 2022-10-27

### Added

- Merge implementations for additional collections, including `LinkedList`.
- Rustdoc for the `Option` and `Result` implementations and the `Mergable` wrapper.
