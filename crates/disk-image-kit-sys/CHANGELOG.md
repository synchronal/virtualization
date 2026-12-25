# Changelog

## Unreleased

## v0.2.0

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.

## v0.1.2

- `BridgedDiskImageLayerType` is `Send + Sync` through
  `#[swift_bridge(Sendable)]`, which has Swift check its `Sendable`, instead
  of `unsafe impl`s.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- swift-bridge FFI for DiskImageKit: every type `disk-image-kit` exposes.
- Typed errors across the bridge.
