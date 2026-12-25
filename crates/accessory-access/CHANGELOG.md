# Changelog

## Unreleased

- Add `USBAccessoryMatchingCriteria::copy`.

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
