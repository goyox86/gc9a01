# Changelog

All notable changes to the `gc9a01` crate are documented here. The
format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

While the crate is pre-`1.0`, breaking changes bump the **minor**
version (`0.y`), per SemVer's `0.x` rule.

## [0.1.0] - 2026-12-30

Initial release.

### Added

- **Core driver** — `ControllerInterface` and `ResetInterface` traits,
  builder pattern, `set_window`, `send_pixels`, sleep, MADCTL, brightness.
- **GC9A01A command set** from the datasheet (V1.0 Preliminary,
  GalaxyCore, 2019/07), including the vendor commands, and
  `open_vendor_gate` to enable those.
- **`embedded-graphics` feature** (on by default), with:
  - Three modes with a `DrawTarget`: unbuffered, single-buffered and
    double-buffered. The single-buffered `flush()` sends only the
    rectangle that changed.
  - `ReadbackTarget` for the two buffered modes, through
    `embedded-graphics-readback`.
  - `Gc9a01Color`, a color trait with implementations for `Rgb565`,
    `Rgb888` and `Gray8`.
- **`Framebuffer`** — static or heap allocated.
- **`DriverResult<T, IFACE, RST>`** — type alias for cleaner function
  signatures.
