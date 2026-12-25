# Changelog

## Unreleased

## v0.2.0

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.

## v0.1.2

- `iousbhost_object_queue` checks for a null queue instead of assuming one
  (`NonNull::new` over `new_unchecked`), narrowing its `unsafe`.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- swift-bridge FFI for IOUSBHost: `IOUSBHostDevice` and `IOUSBHostObject`.
