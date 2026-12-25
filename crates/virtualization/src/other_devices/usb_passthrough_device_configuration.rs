use std::fmt;

use accessory_access::usb_accessory::USBAccessory;

use crate::error::Error;
use crate::other_devices::USBDeviceConfiguration;
use crate::platform::{self, ffi};
use crate::sealed::Sealed;

/// [`VZUSBPassthroughDeviceConfiguration`](https://developer.apple.com/documentation/virtualization/vzusbpassthroughdeviceconfiguration)
///
/// An `AAUSBAccessory` is [`accessory_access::usb_accessory::USBAccessory`].
pub struct USBPassthroughDeviceConfiguration {
  pub(crate) inner: ffi::VZUSBPassthroughDeviceConfiguration,
}

impl USBPassthroughDeviceConfiguration {
  /// [`init(device:)`](https://developer.apple.com/documentation/virtualization/vzusbpassthroughdeviceconfiguration/init(device:))
  pub fn new(device: &USBAccessory) -> Result<Self, Error> {
    platform::supported()?;

    Ok(Self {
      inner: ffi::vz_usb_passthrough_device_configuration_init(accessory_access::bridge::usb_accessory(device)),
    })
  }

  /// [`copy()`](https://developer.apple.com/documentation/objectivec/nsobject-swift.class/copy())
  pub fn copy(&self) -> Self {
    Self {
      inner: self.inner.ns_copy(),
    }
  }
}

impl Clone for USBPassthroughDeviceConfiguration {
  fn clone(&self) -> Self {
    Self {
      inner: self.inner.bridge_retained(),
    }
  }
}

/// The object's `description`.
impl fmt::Debug for USBPassthroughDeviceConfiguration {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.inner.ns_description())
  }
}

impl Sealed for USBPassthroughDeviceConfiguration {
  fn bridge_object(&self) -> &ffi::NSObject {
    self.inner.bridge_object()
  }

  fn bridge_cast(object: &ffi::NSObject) -> Option<Self> {
    ffi::vz_usb_passthrough_device_configuration_bridge_cast(object).map(|inner| Self { inner })
  }
}

impl USBDeviceConfiguration for USBPassthroughDeviceConfiguration {}
