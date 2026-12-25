//===----------------------------------------------------------------------===//
// `VZMacGraphicsDisplay`.
//===----------------------------------------------------------------------===//

// Function names are Rust's, which are snake_case.
// swift-format-ignore-file: AlwaysUseLowerCamelCase

import Virtualization

/// `object as? VZMacGraphicsDisplay`, for an abstract class's object.
func vz_mac_graphics_display_bridge_cast(object: UnsafeRawPointer) throws(BridgedNil) -> VZMacGraphicsDisplay {
  try bridging(bridging(borrowed: object) as NSObject as? VZMacGraphicsDisplay)
}

func vz_mac_graphics_display_pixels_per_inch(this: VZMacGraphicsDisplay) -> Int {
  this.pixelsPerInch
}

func vz_mac_graphics_display_is_hdr_enabled(this: VZMacGraphicsDisplay) -> Bool {
  this.isHDREnabled
}
