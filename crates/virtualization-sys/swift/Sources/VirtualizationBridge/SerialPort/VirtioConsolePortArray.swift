//===----------------------------------------------------------------------===//
// `VZVirtioConsolePortArray`.
//===----------------------------------------------------------------------===//

// Function names are Rust's, which are snake_case.
// swift-format-ignore-file: AlwaysUseLowerCamelCase

import Virtualization

func vz_virtio_console_port_array_maximum_port_count(this: VZVirtioConsolePortArray) -> UInt32 {
  this.maximumPortCount
}

func vz_virtio_console_port_array_subscript(this: VZVirtioConsolePortArray, port_index: Int) throws(BridgedNil)
  -> VZVirtioConsolePort
{
  try bridging(this[port_index])
}
