//===----------------------------------------------------------------------===//
// `VZVirtioQueue`.
//===----------------------------------------------------------------------===//

// Function names are Rust's, which are snake_case.
// swift-format-ignore-file: AlwaysUseLowerCamelCase

import Virtualization

func vz_virtio_queue_next_element(this: VZVirtioQueue) throws(BridgedNil) -> VZVirtioQueueElement {
  try bridging(this.nextElement())
}

func vz_virtio_queue_queue_index(this: VZVirtioQueue) -> UInt16 {
  this.queueIndex
}

func vz_virtio_queue_queue_size(this: VZVirtioQueue) -> UInt16 {
  this.queueSize
}
