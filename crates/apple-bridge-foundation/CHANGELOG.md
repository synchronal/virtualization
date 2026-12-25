# Changelog

## Unreleased

## v0.2.0

### Breaking changes

- Remove all re-exports from the crate root and make its modules public. Import
  `error::NSError`, `mutable_data::NSMutableData`, and
  `property_list::PropertyListValue`.

## v0.1.2

- Replace two `unsafe` blocks with objc2's safe APIs: `NSMutableData`'s
  `replace_range`, and `NSNumber::encoding` to tell floats from integers. A
  number unmatched by Foundation's twelve types now panics instead of
  reading as an integer.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- objc2 Foundation objects and swift-bridge pointer glue.
- `NSError`, `NSMutableData`, and `PropertyListValue` as plain Rust.
