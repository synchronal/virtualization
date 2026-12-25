# Changelog

## Unreleased

## v0.2.0

- Add `AAUSBAccessoryMatchingCriteria::ns_copy`.

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.

## v0.1.2

- `AAUSBAccessory`, `AAUSBAccessoryManager`, and
  `AAUSBAccessoryMatchingCriteria` are `Send + Sync` through
  `#[swift_bridge(Sendable)]`, which has Swift check Apple's `Sendable`,
  instead of `unsafe impl`s.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- swift-bridge FFI for AccessoryAccess: every type `accessory-access` exposes.
