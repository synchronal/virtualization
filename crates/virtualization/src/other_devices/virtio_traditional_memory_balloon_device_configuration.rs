use std::fmt;

use crate::error::Error;
use crate::other_devices::MemoryBalloonDeviceConfiguration;
use crate::platform::{self, ffi};
use crate::sealed::Sealed;

/// [`VZVirtioTraditionalMemoryBalloonDeviceConfiguration`](https://developer.apple.com/documentation/virtualization/vzvirtiotraditionalmemoryballoondeviceconfiguration)
pub struct VirtioTraditionalMemoryBalloonDeviceConfiguration {
  inner: ffi::VZVirtioTraditionalMemoryBalloonDeviceConfiguration,
}

impl VirtioTraditionalMemoryBalloonDeviceConfiguration {
  /// [`init()`](https://developer.apple.com/documentation/virtualization/vzvirtiotraditionalmemoryballoondeviceconfiguration/init())
  pub fn new() -> Result<Self, Error> {
    platform::supported()?;

    Ok(Self {
      inner: ffi::vz_virtio_traditional_memory_balloon_device_configuration_init(),
    })
  }
}

impl Clone for VirtioTraditionalMemoryBalloonDeviceConfiguration {
  fn clone(&self) -> Self {
    Self {
      inner: self.inner.bridge_retained(),
    }
  }
}

/// The object's `description`.
impl fmt::Debug for VirtioTraditionalMemoryBalloonDeviceConfiguration {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.inner.ns_description())
  }
}

impl Sealed for VirtioTraditionalMemoryBalloonDeviceConfiguration {
  fn bridge_object(&self) -> &ffi::NSObject {
    self.inner.bridge_object()
  }

  fn bridge_cast(object: &ffi::NSObject) -> Option<Self> {
    ffi::vz_virtio_traditional_memory_balloon_device_configuration_bridge_cast(object).map(|inner| Self { inner })
  }
}

impl MemoryBalloonDeviceConfiguration for VirtioTraditionalMemoryBalloonDeviceConfiguration {}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
  use super::*;

  #[test]
  fn is_unsupported_off_macos() {
    assert!(matches!(
      VirtioTraditionalMemoryBalloonDeviceConfiguration::new(),
      Err(Error::Unsupported)
    ));
  }
}
