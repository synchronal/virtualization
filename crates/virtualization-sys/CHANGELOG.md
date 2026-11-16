# Changelog

## Unreleased

## v0.1.2

- Swift dispatch queues (`vz_queue`, both `vz_device_queue`s) are now
  checked for null instead of assumed (`NonNull::new` over `new_unchecked`),
  narrowing their `unsafe`.
- `VZEFISignatureList`, `VZEFISignatureDatabaseConfiguration`,
  `VZMacGuestProvisioningOptions`, and `BridgedVZVirtualMachineViewAdaptor`
  are `Send + Sync` through `#[swift_bridge(Sendable)]`, which has Swift check
  their `Sendable`, instead of `unsafe impl`s.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- swift-bridge FFI for Virtualization: every type `virtualization` exposes.
- Foundation, Security, AppKit, and dispatch queue crossings.
- Delegates, completion handlers, and abstract classes across the bridge.
