# Changelog

## Unreleased

## v0.3.0

- Add `USBAccessoryMatchingCriteria::copy`.

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.
- Remove all re-exports from the crate root and make its modules public. Import
  each item from its module, such as
  `accessory_access::usb_accessory::USBAccessory`.
- Remove the re-exports of `NSError` and `PropertyListValue`. Add a dependency
  on `apple-bridge-foundation` and import
  `apple_bridge_foundation::error::NSError` and
  `apple_bridge_foundation::property_list::PropertyListValue`.

## v0.2.0

### Breaking changes

- Stop re-exporting `io_usb_host` and `dispatch2`. Depend on them directly.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- USB accessory manager: registering and unregistering listeners.
- Matching criteria: device and interface dictionaries and structs.
- USB accessories: descriptors, registry ID, open and close.
- AccessoryAccess error codes.
