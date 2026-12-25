# Changelog

## Unreleased

## v0.3.0

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.
- Remove all re-exports from the crate root and make its modules public. Import
  each item from its module, such as `io_usb_host::device::Device`.
- Remove the re-exports of `NSError`, `NSMutableData`, and `PropertyListValue`.
  Add a dependency on `apple-bridge-foundation` and import
  `apple_bridge_foundation::error::NSError`,
  `apple_bridge_foundation::mutable_data::NSMutableData`, and
  `apple_bridge_foundation::property_list::PropertyListValue`.

## v0.2.0

### Breaking changes

- Stop re-exporting `dispatch2`. Depend on it directly.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- Devices: open with interest handlers, matching dictionaries, configure,
  reset.
- Objects: descriptors, device requests, destroy.
- IOUSBHost definitions: descriptor types, request values, options.
