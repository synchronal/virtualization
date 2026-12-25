# Changelog

## Unreleased

## v0.2.0

- Add `ns_copy` for classes that conform to `NSCopying`: a method on concrete
  classes, and a free function for subclasses of abstract classes.
- Add `VZMacGraphicsDisplayConfiguration::vz_enable_hdr` and
  `vz_set_enable_hdr`, and `VZMacGraphicsDisplay::vz_is_hdr_enabled`.
- Fix unsound `Send` and `Sync` implementations for `VZVirtualMachine` and the
  custom Virtio device types, which allowed data races from safe code.

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.
- All `VZVirtualMachine` methods except `vz_queue`, and all methods on its
  devices, now assert that they run on the machine's dispatch queue and trap
  otherwise.
- The machine's queue must be serial. Calls from a concurrent queue trap unless
  made in a barrier block.
- `VZCustomVirtioDevice`, `VZVirtioQueue`, `VZVirtioQueueElement`, and
  `VZVirtioSharedMemoryRegion` methods now assert that they run on the device's
  dispatch queue. `VZCustomVirtioDevice::vz_device_queue`, `vz_delegate`, and
  `vz_set_delegate` are exempt.
- `VZVirtualMachineView::vz_set_virtual_machine` now takes
  `&VZVirtualMachine` instead of `VZVirtualMachine`. It and
  `vz_virtual_machine_view_adaptor_init_virtual_machine` now assert that they
  run on the machine's queue.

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
