# Changelog

## Unreleased

- Swift dispatch queues (`vz_queue`, both `vz_device_queue`s) are now
  checked for null instead of assumed (`NonNull::new` over `new_unchecked`),
  narrowing their `unsafe`.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- swift-bridge FFI for Virtualization: every type `virtualization` exposes.
- Foundation, Security, AppKit, and dispatch queue crossings.
- Delegates, completion handlers, and abstract classes across the bridge.
