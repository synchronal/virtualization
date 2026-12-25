//! Rust bindings for Apple's [vmnet] framework: its networks, which
//! Virtualization's `VZVmnetNetworkDeviceAttachment` connects a virtual
//! machine to.
//!
//! vmnet as Apple ships it, with nothing added. Apple's documentation is this
//! crate's.
//!
//! Where Rust differs from C:
//!
//! - A reference type is a type named for it, without `vmnet_` or `_ref`
//!   (`vmnet_network_ref` is [`Network`]), and its functions are its methods,
//!   named without its prefix (`vmnet_network_configuration_set_mtu` is
//!   [`NetworkConfiguration::set_mtu`]), and without `get_`. The function
//!   that creates one is `new`.
//! - References are shared, as in C: [`Clone`] is the same object, setters
//!   take `&self`, and nothing is `Send` or `Sync`. [`Debug`] is the object's
//!   Core Foundation description. Each releases its reference when dropped.
//! - A [`Return`] other than `Success` is an [`Error`]. A function that
//!   returns `NULL` with a `status` returns `Result<_, Error>`.
//! - `in_addr` and `in6_addr` are [`std::net`]'s addresses; `ether_addr_t`
//!   is its six octets. A pair of out parameters is a tuple returned.
//! - An enum has an `Unknown(rawValue)` case, for one newer than this crate.
//!
//! Off macOS, the same API compiles, and every function that creates a
//! reference fails with [`Error::Unsupported`].
//!
//! [vmnet]: https://developer.apple.com/documentation/vmnet
//! [`Error`]: error::Error
//! [`Error::Unsupported`]: error::Error::Unsupported
//! [`Network`]: network::Network
//! [`NetworkConfiguration::set_mtu`]: network_configuration::NetworkConfiguration::set_mtu
//! [`Return`]: return::Return

pub mod error;
pub mod mode;
pub mod network;
pub mod network_configuration;
mod platform;
pub mod r#return;

// Neither reference type is `Send` or `Sync`, on macOS or off it.
#[cfg(test)]
apple_bridge_foundation::assert_auto_traits! {
  send_sync: [],
  local: [network::Network, network_configuration::NetworkConfiguration],
}

/// What another crate's bridge passes on, e.g. `virtualization`'s
/// `VZVmnetNetworkDeviceAttachment(network:)`. Not for callers.
#[doc(hidden)]
pub mod bridge {
  use crate::network::Network;

  /// The `vmnet-framework-sys` object behind `network`.
  #[cfg(target_os = "macos")]
  pub fn network(network: &Network) -> &vmnet_framework_sys::VmnetNetwork {
    &network.inner
  }

  /// A `Network` of the `vmnet-framework-sys` object another bridge returned.
  #[cfg(target_os = "macos")]
  pub fn network_from(inner: vmnet_framework_sys::VmnetNetwork) -> Network {
    Network { inner }
  }

  /// Off macOS no `Network` exists: this is never called.
  #[cfg(not(target_os = "macos"))]
  pub fn network(network: &Network) -> &Network {
    network
  }

  /// Off macOS no `Network` exists: this is never called.
  #[cfg(not(target_os = "macos"))]
  pub fn network_from(network: Network) -> Network {
    network
  }
}
