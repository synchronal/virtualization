# Changelog

## Unreleased

## v0.2.0

### Breaking changes

- Raise the minimum macOS version from 27.0 to 27.3.
- Remove all re-exports from the crate root and make its modules public. Import
  each item from its module, such as `vmnet_framework::network::Network`. The
  path to `Return` contains a raw identifier:
  `vmnet_framework::r#return::Return`.

## v0.1.1

- Add a README and changelog.
- Move `Return` from `error.rs` to `return.rs`, matching `Return.swift`. The
  public API is unchanged.

## v0.1.0

- Network configurations: host, shared, and bridged modes.
- Subnets, IPv6 prefixes, MTU, external interface.
- DHCP reservations, port forwarding; disabling DHCP, DNS proxy, NAT, router
  advertisement.
- Networks: create, read subnet and prefix.
