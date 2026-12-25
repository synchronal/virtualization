use crate::error::Error;
use crate::foundation;
use crate::platform::ffi;
use crate::sealed::{Sealed, bridge_copy};

/// [`VZGuestProvisioningOptions`](https://developer.apple.com/documentation/virtualization/vzguestprovisioningoptions)
pub trait GuestProvisioningOptions: Sealed {
  /// [`validate()`](https://developer.apple.com/documentation/virtualization/vzguestprovisioningoptions/validate())
  fn validate(&self) -> Result<(), Error> {
    ffi::vz_guest_provisioning_options_validate(self.bridge_object()).map_err(foundation::thrown)
  }

  /// [`copy()`](https://developer.apple.com/documentation/objectivec/nsobject-swift.class/copy())
  fn copy(&self) -> Self
  where
    Self: Sized,
  {
    bridge_copy(self)
  }
}
