# Changelog

All notable changes to this project are documented in this file, generated
automatically from [Conventional Commits](https://www.conventionalcommits.org/)
history by [git-cliff](https://git-cliff.org/).

## [0.5.0] - 2026-12-18

### Features

- *(encode)* Write start tags and attributes without an Event

- *(encode)* Convert XML into any Write without collecting attributes

- *(encode)* Add limits checked during XML conversion


### Bug Fixes

- *(serde)* Limit nesting to 128 levels when deserializing


### Performance

- *(decode)* Parse large start tags in linear time when streaming

- *(serde)* Group child elements by name in linear time


### Documentation

- *(changelog)* Update CHANGELOG.md for v0.4.0

- Split README into design, AOSP verification, benchmarks and contributing docs

- Describe memory use and limits for untrusted input

- Update the limits that apply when reading ABX


### Testing

- *(encode)* Pin xml_to_abx output to 0.4.0 bytes

- *(encode)* Check peak memory of XML conversion on hostile documents

- *(fuzz)* Add a cargo-fuzz target for XML conversion with limits

- *(encode)* Check custom entities in attribute values are rejected


### Miscellaneous Tasks

- *(deps)* Bump Swatinem/rust-cache from 2.9.2 to 2.9.3

- *(deps)* Bump Swatinem/rust-cache from 2.9.2 to 2.9.3

- *(deps)* Bump smol_str from 0.3.6 to 0.3.7

- *(deps)* Bump smol_str from 0.3.6 to 0.3.7

- *(deps)* Bump winnow from 1.0.4 to 1.0.5

- *(deps)* Bump winnow from 1.0.4 to 1.0.5

- *(deps)* Bump softprops/action-gh-release from 3.0.3 to 3.0.6

- *(deps)* Bump softprops/action-gh-release from 3.0.3 to 3.0.6

- *(deps)* Bump serde from 1.0.229 to 1.0.230

- *(deps)* Bump serde from 1.0.229 to 1.0.230

- *(deps)* Bump quick-xml from 0.41.0 to 0.42.0

- *(release)* V0.5.0


### Other

- Raise MSRV to 1.89 and update lockfile


## [0.4.0] - 2026-10-08

### Features

- Rename the serialize feature to serde


### Refactor

- Share one winnow event grammar between slice and stream parsers


### Documentation

- Document public API following Rust API guidelines

- *(readme)* Describe shared winnow grammar and refresh decode benchmarks

- *(decode)* Fix AbxError intra-doc links in AbxStreamParser


### Miscellaneous Tasks

- *(deps)* Bump softprops/action-gh-release from 3.0.2 to 3.0.3

- *(deps)* Bump softprops/action-gh-release from 3.0.2 to 3.0.3

- *(deps)* Bump orhun/git-cliff-action from 4.8.0 to 4.9.0

- *(deps)* Bump orhun/git-cliff-action from 4.8.0 to 4.9.0

- *(deps)* Bump orhun/git-cliff-action from 4.9.0 to 4.9.1

- *(deps)* Bump orhun/git-cliff-action from 4.9.0 to 4.9.1

- *(deps)* Bump thiserror from 2.0.20 to 2.0.21

- *(deps)* Bump thiserror from 2.0.20 to 2.0.21

- *(deps)* Bump faster-hex from 0.10.0 to 0.10.1

- *(deps)* Bump faster-hex from 0.10.0 to 0.10.1

- Trim comments in tests, benches, examples and AOSP harness

- *(release)* Bump version to 0.4.0


## [0.3.1] - 2026-08-29

### Features

- Rename lib from abx to android_abx


### Documentation

- *(changelog)* Update CHANGELOG.md for v0.2.1

- Update README.md with latest version of the lib


### Miscellaneous Tasks

- *(deps)* Bump thiserror from 2.0.19 to 2.0.20

- *(deps)* Bump base64 from 0.23.0 to 0.23.1

- *(deps)* Bump base64 from 0.23.0 to 0.23.1

- *(deps)* Bump Swatinem/rust-cache from 2.9.1 to 2.9.2

- *(deps)* Bump Swatinem/rust-cache from 2.9.1 to 2.9.2

- Remove unnecessary comment

- *(release)* Bump version to 0.3.0


## [0.2.1] - 2026-07-23

### Features

- *(decode)* Add AbxParser::write_xml for parity with AbxStreamParser


### Performance

- *(decode)* Stop AbxStreamParser from compacting on every event


### Documentation

- *(changelog)* Update CHANGELOG.md for v0.2.0

- *(readme)* Refresh Benchmarks section after streaming decode fix


### Miscellaneous Tasks

- *(release)* Bump version to 0.2.1


## [0.2.0] - 2026-07-23

### Bug Fixes

- Return Result<Option<T>> from find_attribute/attributes_of


### Refactor

- *(encode)* Dedupe write_utf into write_bytes_blob


### Documentation

- *(changelog)* Update CHANGELOG.md for v0.1.1


### Testing

- Drop redundant test_ prefix in parser_tests.rs


### Miscellaneous Tasks

- Add [lints] table to Cargo.toml

- *(release)* Bump version to 0.2.0


## [0.1.1] - 2026-07-23

### Features

- *(release)* Auto-generate CHANGELOG.md via git-cliff on each tag


### Styling

- Remove section-divider banner comments


### CI

- Add GitHub Actions workflow to test every commit and PR

- Harden CI workflow, add Dependabot config and status badges


### Miscellaneous Tasks

- *(deps)* Update serde to 1.0.229

- *(deps)* Update criterion 0.5 -> 0.8

- *(deps)* Update faster-hex 0.9 -> 0.10

- *(deps)* Update base64 0.22 -> 0.23

- *(deps)* Update thiserror 1 -> 2

- *(deps)* Update nom 7 -> 8

- *(release)* Bump version to 0.1.1


## [0.1.0] - 2026-07-23

### Features

- *(abx)* Add base implementation of the abx parser in stream and vec

- *(serde)* Add serde Deserialize support for ABX elements

- *(encode)* Add AbxWriter and events_to_abx low-level ABX encoder

- *(encode)* Add xml_to_abx XML-to-ABX encoding behind xml feature

- *(writer)* Reject too-long strings/byte blobs, matching AOSP's u16 length cap; stop tracking AI/editor config


### Bug Fixes

- *(stream)* Use nom streaming parsers for correct partial-read handling

- *(core)* Correct TYPE_* data-type nibble constants to match real AOSP

- *(event)* Render negative TYPE_INT_HEX/TYPE_LONG_HEX like real AOSP


### Performance

- *(bench)* Add criterion benchmarks for parsing and deserialization

- *(bench)* Add benchmarks for AbxWriter and xml_to_abx


### Refactor

- *(tests)* Extract ABX wire-format builders into shared module

- *(src)* Split decode/serde into submodules, extract wire.rs and event.rs


### Documentation

- *(lib)* Document ABX vs AXML as unrelated formats

- Add project guide and README

- Document encoder, AOSP verification, and fixture provenance

- Update README title to Android-ABX

- Document pre-commit setup in README


### Testing

- Add real xml2abx-encoded fixtures and AOSP regression tests

- Add reproducible AOSP verification harness

- Regenerate ABX fixtures from real AOSP, add byte-level oracle tests


### Styling

- Apply cargo fmt


### CI

- Add GitHub Actions workflow to publish to crates.io on tag push

- Create a GitHub release after a successful crates.io publish


### Miscellaneous Tasks

- Prepare crate for crates.io publication as android-abx

- Add repository/homepage/documentation to Cargo.toml

- Add pre-commit hooks for rustfmt, clippy, and Conventional Commits



