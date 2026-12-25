# Changelog

## Unreleased

## v0.3.0

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.
- Remove all re-exports from the crate root and make its modules public. Import
  each item from its module, such as `disk_image_kit::disk_image::DiskImage`.
- Remove the re-export of `NSError`. Add a dependency on
  `apple-bridge-foundation` and import `apple_bridge_foundation::error::NSError`.

## v0.2.0

### Breaking changes

- Stop re-exporting `url` and `uuid`. Depend on them directly.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- Disk images: create, open, inspect, truncate.
- RAW and ASIF formats, ASIF layers.
- Stacked images: appending layers, caches, overlays.
- Typed DiskImageKit errors.
