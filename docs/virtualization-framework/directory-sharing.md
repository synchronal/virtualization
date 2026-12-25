# Directory Sharing

Exposes host directories to a guest through a Virtio file system device. A device configuration holds a directory share (single, multiple, or Rosetta); the running device exposes the same share. Guests need macOS 13 or later, or a Linux kernel with `CONFIG_VIRTIO_FS`.

## VZDirectoryShare

`class VZDirectoryShare: NSObject`

Base class for exposing host directories to a guest. Not created directly; use `VZSingleDirectoryShare`, `VZMultipleDirectoryShare`, or `VZLinuxRosettaDirectoryShare`.

## VZSharedDirectory

`class VZSharedDirectory: NSObject`

A host directory that can be exposed to a guest.

- `init(url: URL, readOnly: Bool)`: `url` must be a local file URL pointing to an existing directory.
- `var url: URL { get }`
- `var isReadOnly: Bool { get }`: whether the guest sees it as read-only.

## VZSingleDirectoryShare

`class VZSingleDirectoryShare: VZDirectoryShare`

Exposes one host directory to the guest.

- `init(directory: VZSharedDirectory)`
- `var directory: VZSharedDirectory { get }`

## VZMultipleDirectoryShare

`class VZMultipleDirectoryShare: VZDirectoryShare`

Exposes multiple host directories to the guest, each under a name.

- `convenience init()`: starts with no directories.
- `init(directories: [String : VZSharedDirectory])`: keys are directory names; an invalid name raises an exception.
- `var directories: [String : VZSharedDirectory] { get }`: an invalid key raises an exception.
- `class func validateName(_ name: String) throws`: the name must not be empty, contain file-system-unsafe characters, exceed `NAME_MAX`, or be reserved, such as `.` or `..`, among other restrictions. The error says why it is invalid.
- `class func canonicalizedName(from name: String) -> String?`: nil when no valid name can be produced; any non-nil result is valid.

## VZDirectorySharingDeviceConfiguration

`class VZDirectorySharingDeviceConfiguration: NSObject, NSCopying`

Base class for directory sharing device configurations. Not created directly; use `VZVirtioFileSystemDeviceConfiguration`.

## VZVirtioFileSystemDeviceConfiguration

`class VZVirtioFileSystemDeviceConfiguration: VZDirectorySharingDeviceConfiguration, NSCopying`

Configures a Virtio file system device that exposes host directories to a guest under a tag.

- `init(tag: String)`: the tag must be valid.
- `class func validateTag(_ tag: String) throws`: the tag must be non-empty and under 36 UTF-8 bytes. The error says why it is invalid.
- `var tag: String { get set }`: the label the guest mounts the device by. Must be valid.
- `var share: VZDirectoryShare? { get set }`: accepts single, multiple, and Rosetta shares.
- `class var macOSGuestAutomountTag: String { get }`: a macOS 13 or later guest mounts a device with this tag automatically, at `/Volumes/My Shared Files`.

## VZDirectorySharingDevice

`class VZDirectorySharingDevice: NSObject`

Base class for a directory sharing device in a running virtual machine. Not created directly; devices come from `VZVirtualMachine.directorySharingDevices`, each typed to match its configuration (a `VZVirtioFileSystemDeviceConfiguration` produces a `VZVirtioFileSystemDevice`).

## VZVirtioFileSystemDevice

`class VZVirtioFileSystemDevice: VZDirectorySharingDevice`

Exposes host resources to the guest as a file system mount. Host files are read and written as the effective user, so files that user can't access stay inaccessible; guest changes to a host file's UID or GID are ignored.

- `var tag: String { get }`: the label the guest mounts the device by.
- `var share: VZDirectoryShare? { get set }`: set it to change what a running guest sees. Setting a `VZLinuxRosettaDirectoryShare` is unsupported and raises an exception.

## VZLinuxRosettaAvailability

`enum VZLinuxRosettaAvailability: Sendable`

Whether the host has Rosetta for Linux binaries. Apple silicon only.

- `init?(rawValue: Int)`
- `case notSupported` (0)
- `case notInstalled` (1)
- `case installed` (2)

## VZLinuxRosettaDirectoryShare

`class VZLinuxRosettaDirectoryShare: VZDirectoryShare`

Exposes Rosetta in a shared directory so a Linux guest can translate x86_64 binaries. Apple silicon only.

- `init() throws`: throws if Rosetta is unavailable for a directory share.
- `class func installRosetta(completionHandler: @escaping @Sendable ((any Error)?) -> Void)`: macOS 27 includes Intel binary translation, so this returns immediately; macOS 26 and earlier download and install Rosetta if needed, prompting the user. The error is nil on success. The handler is called on an arbitrary queue.
- `class func installRosetta() async throws`
- `class var availability: VZLinuxRosettaAvailability { get }`: always `.installed` on macOS 27.
- `var cachingOptions: VZLinuxRosettaDirectoryShare.CachingOptions? { get }`: translation caching and the socket type for reaching the Rosetta daemon.
- `func setCachingOptions(_ cachingOptions: VZLinuxRosettaDirectoryShare.CachingOptions?) throws`: in Objective-C, making the options fails if the socket's name or path is over its maximum length.

## VZLinuxRosettaDirectoryShare.CachingOptions

`enum CachingOptions`

How Rosetta in the guest communicates with the Rosetta translation daemon. Apple silicon only.

- `case abstractSocket(String)`: an Abstract Socket name of at most `maximumNameLength` UTF-8 bytes.
- `case unixSocket(String)`: a Unix Domain Socket path of at most `maximumPathLength` UTF-8 bytes. Caching works only if the guest has a directory at the path.
- `static var defaultUnixSocket: VZLinuxRosettaDirectoryShare.CachingOptions { get }`: a Unix Domain Socket at `/run/rosettad/rosetta.sock`.
- `static var maximumNameLength: Int { get }`: the limit from Linux `sockaddr_un`.
- `static var maximumPathLength: Int { get }`: the limit from Linux `sockaddr_un`.
