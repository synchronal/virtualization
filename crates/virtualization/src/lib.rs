//! Rust bindings for Apple's [Virtualization] framework.
//!
//! Virtualization as Apple ships it, with nothing added. Names drop `VZ` and
//! members are snake case; Apple's documentation is this crate's.
//!
//! Where Rust differs from Swift:
//!
//! - Objects are shared references, as in Swift: [`Clone`] is the same
//!   object, setters take `&self`, and nothing is `Send` or `Sync` but
//!   [`VirtualMachine`] and [`MacOSInstaller`], which move onto the machine's
//!   queue, a [`CustomVirtioDevice`] and its queues, their elements, and its
//!   shared memory regions, which move onto the device's, and what Apple
//!   declares `Sendable`. [`Debug`] is the object's `description`.
//! - A class that conforms to `NSCopying` has a `copy` method. Most classes
//!   return a new object. Some return the original, including mutable ones such
//!   as [`USBMassStorageDeviceConfiguration`].
//! - Except where documented, methods on a machine and its devices assert that
//!   they run on the machine's queue, and methods on a custom Virtio device
//!   assert that they run on the device's queue. They trap otherwise.
//!   Virtualization checks this in only some methods. Without a check, the
//!   others would allow data races from safe code.
//! - An abstract class is a sealed trait, implemented by its subclasses. A
//!   member that returns one takes the subclass to cast it to, as Swift's
//!   `as?`, and returns `None` when it is another. An array of one is a slice
//!   of trait objects going in, and a `Vec` of each element cast coming out.
//! - `URL` is [`url::Url`] and `UUID` is [`uuid::Uuid`]; a dispatch queue is
//!   [`dispatch2`]'s.
//!   A `TimeInterval` is its seconds, an `f64`, and an `OperatingSystemVersion`
//!   is [`OperatingSystemVersion`]. A `FileHandle` is its descriptor: an
//!   [`OwnedFd`](std::os::fd::OwnedFd) going in, a
//!   [`BorrowedFd`](std::os::fd::BorrowedFd) coming out.
//! - A completion handler is a closure, called on the queue Virtualization
//!   calls Swift's on. A delegate is a trait object, held as weakly as Swift
//!   holds its delegate.
//! - DiskImageKit's types are [`disk_image_kit`]'s, vmnet's are
//!   [`vmnet_framework`]'s, and AccessoryAccess's are [`accessory_access`]'s.
//!   Security's `SecCertificate` is [`SecCertificate`], made from and read as
//!   its DER bytes. Core Graphics' `CGSize` is [`CGSize`], its `width` and `height`.
//!   AppKit's `NSScreen` is [`NSScreen`], from `screens` and `main`, which
//!   take a [`MainThreadMarker`]: they're `@MainActor`.
//! - Host memory a shared memory region maps is [`MemoryPages`], from
//!   Foundation's `NSAllocateMemoryPages`, which the region holds while it's
//!   mapped: never a raw pointer the guest could outlive.
//! - An enum has an `Unknown(rawValue)` case, for one newer than this crate.
//! - Initializers, class members, throwing members, and members that take or
//!   return a URL return `Result<_, Error>`.
//!
//! Off macOS, the same API compiles, and every initializer and class member
//! fails with [`Error::Unsupported`].
//!
//! [Virtualization]: https://developer.apple.com/documentation/virtualization
//! [`CGSize`]: core_graphics::CGSize
//! [`CustomVirtioDevice`]: custom_virtio_devices::CustomVirtioDevice
//! [`Error::Unsupported`]: error::Error::Unsupported
//! [`MacOSInstaller`]: macos::MacOSInstaller
//! [`MainThreadMarker`]: app_kit::MainThreadMarker
//! [`MemoryPages`]: foundation::MemoryPages
//! [`NSScreen`]: app_kit::NSScreen
//! [`OperatingSystemVersion`]: foundation::OperatingSystemVersion
//! [`SecCertificate`]: security::SecCertificate
//! [`USBMassStorageDeviceConfiguration`]: storage::USBMassStorageDeviceConfiguration
//! [`VirtualMachine`]: virtual_machine::VirtualMachine

pub mod app_kit;
pub mod boot_loader;
pub mod core_graphics;
pub mod custom_virtio_devices;
pub mod directory_sharing;
pub mod error;
pub mod foundation;
pub mod graphics;
pub mod guest_memory_mapping;
pub mod guest_provisioning_options;
pub mod macos;
pub mod network;
pub mod other_devices;
mod platform;
mod sealed;
pub mod security;
pub mod serial_port;
pub mod storage;
pub mod virtual_machine;
pub mod virtual_machine_configuration;
pub mod virtual_machine_view;

// Each class is `Send + Sync` off macOS exactly where virtualization-sys makes
// it so on macOS.
#[cfg(test)]
apple_bridge_foundation::assert_auto_traits! {
  send_sync: [
    boot_loader::EFISignature,
    boot_loader::EFISignatureDatabaseConfiguration,
    boot_loader::EFISignatureList,
    custom_virtio_devices::CustomVirtioDevice,
    custom_virtio_devices::VirtioQueue,
    custom_virtio_devices::VirtioQueueElement,
    custom_virtio_devices::VirtioSharedMemoryRegion,
    foundation::MemoryPages,
    macos::MacGuestProvisioningOptions,
    macos::MacOSInstaller,
    security::SecCertificate,
    virtual_machine::VirtualMachine,
    virtual_machine_view::VirtualMachineViewAdaptor,
  ],
  local: [
    app_kit::MainThreadMarker,
    app_kit::NSScreen,
    boot_loader::EFIBootLoader,
    boot_loader::EFIVariableStore,
    boot_loader::GenericMachineIdentifier,
    boot_loader::GenericPlatformConfiguration,
    boot_loader::LinuxBootLoader,
    custom_virtio_devices::CustomVirtioDeviceConfiguration,
    custom_virtio_devices::CustomVirtioDeviceDelegateProvider,
    custom_virtio_devices::NegotiatedVirtioFeatureSet,
    custom_virtio_devices::VirtioDeviceSpecificConfiguration,
    custom_virtio_devices::VirtioFeatureSet,
    custom_virtio_devices::VirtioSharedMemoryRegionConfiguration,
    directory_sharing::MultipleDirectoryShare,
    directory_sharing::SharedDirectory,
    directory_sharing::SingleDirectoryShare,
    directory_sharing::VirtioFileSystemDevice,
    directory_sharing::VirtioFileSystemDeviceConfiguration,
    graphics::HostAudioInputStreamSource,
    graphics::HostAudioOutputStreamSink,
    graphics::MacGraphicsDevice,
    graphics::MacGraphicsDeviceConfiguration,
    graphics::MacGraphicsDisplay,
    graphics::MacGraphicsDisplayConfiguration,
    graphics::MacKeyboardConfiguration,
    graphics::MacTrackpadConfiguration,
    graphics::USBKeyboardConfiguration,
    graphics::USBScreenCoordinatePointingDeviceConfiguration,
    graphics::VirtioGraphicsDevice,
    graphics::VirtioGraphicsDeviceConfiguration,
    graphics::VirtioGraphicsScanout,
    graphics::VirtioGraphicsScanoutConfiguration,
    graphics::VirtioSoundDeviceConfiguration,
    graphics::VirtioSoundDeviceInputStreamConfiguration,
    graphics::VirtioSoundDeviceOutputStreamConfiguration,
    guest_memory_mapping::GuestMemoryMapping,
    macos::MacAuxiliaryStorage,
    macos::MacHardwareModel,
    macos::MacMachineIdentifier,
    macos::MacOSBootLoader,
    macos::MacOSConfigurationRequirements,
    macos::MacOSRestoreImage,
    macos::MacOSVirtualMachineStartOptions,
    macos::MacPlatformConfiguration,
    network::BridgedNetworkDeviceAttachment,
    network::BridgedNetworkInterface,
    network::FileHandleNetworkDeviceAttachment,
    network::MACAddress,
    network::NATNetworkDeviceAttachment,
    network::NetworkDevice,
    network::VirtioNetworkDeviceConfiguration,
    network::VmnetNetworkDeviceAttachment,
    other_devices::USBPassthroughDevice,
    other_devices::USBPassthroughDeviceConfiguration,
    other_devices::VirtioEntropyDeviceConfiguration,
    other_devices::VirtioTraditionalMemoryBalloonDevice,
    other_devices::VirtioTraditionalMemoryBalloonDeviceConfiguration,
    other_devices::XHCIController,
    other_devices::XHCIControllerConfiguration,
    serial_port::FileHandleSerialPortAttachment,
    serial_port::FileSerialPortAttachment,
    serial_port::SpiceAgentPortAttachment,
    serial_port::VirtioConsoleDevice,
    serial_port::VirtioConsoleDeviceConfiguration,
    serial_port::VirtioConsoleDeviceSerialPortConfiguration,
    serial_port::VirtioConsolePort,
    serial_port::VirtioConsolePortArray,
    serial_port::VirtioConsolePortConfiguration,
    serial_port::VirtioConsolePortConfigurationArray,
    serial_port::VirtioSocketConnection,
    serial_port::VirtioSocketDevice,
    serial_port::VirtioSocketDeviceConfiguration,
    serial_port::VirtioSocketListener,
    storage::DiskBlockDeviceStorageDeviceAttachment,
    storage::DiskImageStorageDeviceAttachment,
    storage::NVMExpressControllerDeviceConfiguration,
    storage::NetworkBlockDeviceStorageDeviceAttachment,
    storage::USBMassStorageDevice,
    storage::USBMassStorageDeviceConfiguration,
    storage::VirtioBlockDeviceConfiguration,
    virtual_machine_configuration::VirtualMachineConfiguration,
    virtual_machine_view::VirtualMachineView,
  ],
}
