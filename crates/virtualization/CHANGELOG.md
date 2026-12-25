# Changelog

## Unreleased

## v0.3.0

- Add `copy` to every type whose Virtualization class conforms to `NSCopying`,
  including `VirtualMachineConfiguration` and the device configurations.
- Add `MacGraphicsDisplayConfiguration::enable_hdr` and `set_enable_hdr`, and
  `MacGraphicsDisplay::is_hdr_enabled`.
- Fix data races in `NetworkDevice::set_attachment`,
  `VirtioConsolePort::set_attachment`, and `VirtioQueueElement` that could
  segfault from safe code.

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.
- Remove all re-exports from the crate root and make its modules public. Import
  each item from its module, such as
  `virtualization::virtual_machine::VirtualMachine` or
  `virtualization::graphics::MacGraphicsDisplay`.
- Remove the re-export of `NSError`. Add a dependency on
  `apple-bridge-foundation` and import `apple_bridge_foundation::error::NSError`.
- All `VirtualMachine` methods except `queue`, and all methods on its devices,
  now assert that they run on the machine's dispatch queue and trap otherwise.
  Previously, Virtualization enforced this for only some methods. In
  particular, `state` can no longer be read from other queues.
- The machine's queue must be serial. Calls from a concurrent queue trap unless
  made in a barrier block.
- `CustomVirtioDevice`, `VirtioQueue`, `VirtioQueueElement`, and
  `VirtioSharedMemoryRegion` methods now assert that they run on the device's
  dispatch queue. `CustomVirtioDevice::device_queue`, `delegate`, and
  `set_delegate` are exempt. The delegate method
  `custom_virtio_configuration_did_create_device` runs on the machine's queue,
  so it must dispatch any other device calls to the device's queue.
- `VirtualMachineView::set_virtual_machine` and
  `VirtualMachineViewAdaptor::new` now assert that they run on the machine's
  queue. To display a machine whose queue isn't the main queue, use an adaptor.

## v0.2.0

### Breaking changes

- Stop re-exporting `disk_image_kit`, `vmnet_framework`, `accessory_access`,
  `io_usb_host`, `dispatch2`, `url`, and `uuid`. Depend on them directly.

## v0.1.1

- Add a README and changelog.

## v0.1.0

- Virtual machines: configuration, validation, start/stop/pause/resume,
  save/restore, delegate.
- Boot loaders: Linux, EFI (variable stores, signature databases), macOS.
- Platforms: generic and Mac (hardware models, machine identifiers, auxiliary
  storage).
- macOS guests: restore images, configuration requirements, installer,
  provisioning options.
- Storage: Virtio block, NVMe, USB mass storage; disk image, block device, and
  NBD attachments.
- Networking: Virtio network; NAT, bridged, file handle, and vmnet
  attachments.
- Serial ports and consoles: Virtio console ports, file and file handle
  attachments, SPICE agent.
- Sockets: Virtio vsock connections and listeners.
- Directory sharing: Virtio file system, single and multiple shares.
- Graphics: Mac and Virtio displays, display observers, `VirtualMachineView`.
- Input: USB and Mac keyboards, USB pointing device, Mac trackpad.
- Audio: Virtio sound, host input and output streams.
- Other devices: entropy, memory balloon, XHCI controller, USB passthrough.
- Custom Virtio devices: queues, elements, shared memory, guest memory
  mapping.
