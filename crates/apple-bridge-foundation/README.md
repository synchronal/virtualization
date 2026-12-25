# apple-bridge-foundation

Foundation as the [`virtualization`] `-sys` crates share it: [objc2]'s objects
and the glue for passing them through [swift-bridge], plus `NSError`,
`NSMutableData`, and `PropertyListValue` as plain Rust.

The safe crates' public APIs use those last three types; depend on this crate to
name them. The `objc` module is internal to the `-sys` crates, with no stability
promise.

Development and testing: see the [main README].

MIT licensed.

[`virtualization`]: https://crates.io/crates/virtualization
[objc2]: https://github.com/madsmtm/objc2
[swift-bridge]: https://github.com/chinedufn/swift-bridge
[main README]: https://github.com/synchronal/virtualization#development
