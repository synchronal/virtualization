//===----------------------------------------------------------------------===//
// `VZVirtioTraditionalMemoryBalloonDevice`.
//===----------------------------------------------------------------------===//

// Function names are Rust's, which are snake_case.
// swift-format-ignore-file: AlwaysUseLowerCamelCase

import Virtualization

/// `object as? VZVirtioTraditionalMemoryBalloonDevice`, for an abstract
/// class's object.
func vz_virtio_traditional_memory_balloon_device_bridge_cast(object: UnsafeRawPointer) throws(BridgedNil)
  -> VZVirtioTraditionalMemoryBalloonDevice
{
  try bridging(bridging(borrowed: object) as NSObject as? VZVirtioTraditionalMemoryBalloonDevice)
}

func vz_virtio_traditional_memory_balloon_device_target_virtual_machine_memory_size(
  this: VZVirtioTraditionalMemoryBalloonDevice
) -> UInt64 {
  this.targetVirtualMachineMemorySize
}

func vz_virtio_traditional_memory_balloon_device_set_target_virtual_machine_memory_size(
  this: VZVirtioTraditionalMemoryBalloonDevice,
  target_virtual_machine_memory_size: UInt64
) {
  this.targetVirtualMachineMemorySize = target_virtual_machine_memory_size
}
