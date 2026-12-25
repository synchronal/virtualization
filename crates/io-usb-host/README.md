# io-usb-host

Rust bindings for Apple's [IOUSBHost] framework: `IOUSBHostDevice`, which
AccessoryAccess opens. Apple's API, nothing added.

- macOS 27.3+, Xcode, Rust 1.98+. Elsewhere, calls fail with
  `Error::Unsupported`.
- Used in the public API of [`accessory-access`].

Development and testing: see the [main README].

MIT licensed.

[IOUSBHost]: https://developer.apple.com/documentation/iousbhost
[`accessory-access`]: https://crates.io/crates/accessory-access
[main README]: https://github.com/synchronal/virtualization#development
