# gc9a01

A `no_std` Rust driver for the **Galaxycore GC9A01A** a-Si TFT-LCD single-chip
driver (240×240, RGB).

The GC9A01 is the controller behind most 1.28″ round LCD modules driven over
4-line SPI. It powers boards such as the **Seeed Studio Round Display for
XIAO** and many AliExpress-class round display modules.

This crate mirrors the architecture of the sibling
[`st77916`](https://github.com/goyox86/st77916) and
[`st7789v2`](https://github.com/goyox86/st7789v2) drivers — same
`ControllerInterface` / `ResetInterface` traits, same builder, same three
buffering modes.

## Features

- Generic over communication interface — implement `ControllerInterface` for
  4-line SPI, 8080-I/II parallel, or any other bus the GC9A01 supports.
- Generic over reset pin — GPIO, I²C expander, or any other mechanism via
  `ResetInterface`. Pass a no-op impl on boards (like the Seeed Round Display)
  that don't wire RESX to the host.
- **Three buffering modes** selected at compile-time via a generic parameter
  (requires the `embedded-graphics` feature):
  - **Unbuffered DrawTarget** — zero RAM, each draw is a hardware transaction.
  - **Single-buffered** — internal framebuffer with `DrawTarget` support and
    automatic dirty band tracking (only changed rows are flushed).
  - **Double-buffered** — two framebuffers for overlapping render and flush on
    hardware with separate CPU/DMA memory buses.
- Builder pattern with `with_init_commands()` for vendor-specific panel init
  sequences (the GC9A01's gamma + power blocks are highly panel-dependent and
  gated behind the `INREGEN1` / `INREGEN2` register-enable pair).
- Static or heap-allocated framebuffer.
- RGB565, RGB888, and Gray8 color formats.
- Full GC9A01 command set from the datasheet
  (V1.0 Preliminary, Galaxycore, 2019-07-02), with section + page references
  on every constant.

## Cargo features

| Feature              | Default | Description                                       |
| -------------------- | ------- | ------------------------------------------------- |
| `embedded-graphics`  | **yes** | `DrawTarget` support, buffering modes, color trait |

Without the feature the crate provides the core driver (commands,
`set_window`, `send_pixels`, sleep, MADCTL, brightness) with zero dependency
on `embedded-graphics-core`.

```toml
# Default — includes embedded-graphics integration
[dependencies]
gc9a01 = "0.1"

# Without embedded-graphics (raw driver only)
[dependencies]
gc9a01 = { version = "0.1", default-features = false }
```

## Usage

```rust,ignore
use gc9a01::{Gc9a01, DisplaySize, ColorMode};
use gc9a01::{Buffered, Framebuffer, framebuffer_size};
use embedded_graphics::pixelcolor::Rgb565;

const SIZE: DisplaySize = DisplaySize::NATIVE; // 240 × 240
const FB_SIZE: usize = framebuffer_size(SIZE, ColorMode::Rgb565);

// PANEL_INIT is your panel's vendor init table — `(cmd, &data, delay_ms)`
// tuples. Must include the INREGEN1 / INREGEN2 gate before any F0/F1/F2/F3
// gamma or C1/C3/C4/C9/A7 power command.
let mut display = Gc9a01::builder(spi_interface, reset, SIZE)
    .with_init_commands(&PANEL_INIT)
    .buffered::<Rgb565>(Framebuffer::heap::<FB_SIZE>())
    .build(ColorMode::Rgb565, &mut delay)?;

use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Circle, PrimitiveStyle};

Circle::new(Point::new(100, 100), 50)
    .into_styled(PrimitiveStyle::with_fill(Rgb565::RED))
    .draw(&mut display)?;
display.flush()?;  // pushes only the dirty rows
```

See [`commands`](src/commands.rs) for the full GC9A01 register set with
datasheet section + page references.

## Boards

The driver has been used to bring up:

- Seeed Studio Round Display for XIAO (1.28″, 240×240, GC9A01A)

## License

MIT OR Apache-2.0.
