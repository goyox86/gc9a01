//! # GC9A01 Driver Crate
//!
//! An `embedded-graphics` compatible driver for the Galaxycore GC9A01A
//! a-Si TFT-LCD single-chip driver (240×240, RGB, round 1.28″).
//!
//! The driver is generic over the communication interface and reset pin,
//! allowing it to work with SPI or any other bus by implementing
//! [`ControllerInterface`] and [`ResetInterface`].
//!
//! ## Buffering modes
//!
//! The builder defaults to an **unbuffered** instance. Three additional modes
//! are available when the `embedded-graphics` cargo feature is enabled
//! (default):
//!
//! | Mode | Type | RAM | `DrawTarget` | Flush |
//! |------|------|-----|-------------|-------|
//! | Unbuffered (default) | `Gc9a01<I, R>` | 0 | No | `send_pixels()` |
//! | Unbuffered DrawTarget | `Gc9a01<I, R, Unbuffered<C>>` | 0 | Yes (fallible) | Each draw -> HW |
//! | **Single-buffered** | `Gc9a01<I, R, Buffered<C>>` | 1× FB | Yes (infallible) | `flush()` (dirty-aware) |
//! | **Double-buffered** | `Gc9a01<I, R, DoubleBuffered<C>>` | 2× FB | Yes (infallible) | `swap_buffers()` + `flush_front()` |
//!
//! A 240×240 RGB565 framebuffer is ~115 KiB — manageable on most MCUs but
//! worth budgeting for on tighter targets.
//!
//! ## Single-buffered with dirty tracking
//!
//! The recommended mode for most applications. All `DrawTarget` operations
//! write to the internal framebuffer and automatically track which rows were
//! modified. [`flush()`](Gc9a01::flush) sends only the dirty band — a single
//! contiguous slice with no allocation. If nothing changed, `flush()` is a
//! no-op.
//!
//! ```ignore
//! let mut display = Gc9a01::builder(iface, reset, size)
//!     .with_init_commands(&PANEL_INIT)
//!     .buffered::<Rgb565>(Framebuffer::heap::<FB_SIZE>())
//!     .build(ColorMode::Rgb565, &mut delay)?;
//!
//! Circle::new(Point::new(100, 100), 50)
//!     .into_styled(PrimitiveStyle::with_fill(Rgb565::RED))
//!     .draw(&mut display)?;
//! display.flush()?;  // sends only the affected rows
//! ```
//!
//! ## Init commands
//!
//! The GC9A01's vendor (Level 3) commands are gated by the
//! [`commands::INREGEN1`] / [`commands::INREGEN2`] sequence and tend to be
//! panel-specific (gamma, frame rate, charge-pump dividers). Pass your
//! panel's init table via [`Gc9a01Builder::with_init_commands`]. If you
//! omit it, the driver falls back to a minimal MIPI DCS sequence
//! (SWRESET / SLPOUT / COLMOD / MADCTL / DISPON) which gets pixels on
//! screen on most modules but skips the vendor gamma/power tuning.
//!
//! ## Platform access
//!
//! [`interface_mut()`](Gc9a01::interface_mut) exposes the underlying
//! [`ControllerInterface`] for platform-specific operations (e.g.
//! non-blocking DMA flush) that go beyond the trait's synchronous API.
//!
//! See [`commands`] for the full register set from the datasheet.

#![no_std]

extern crate alloc;

pub mod commands;

// -- embedded-graphics integration (single feature gate) --------------------
#[cfg(feature = "embedded-graphics")]
mod embedded_graphics;
#[cfg(feature = "embedded-graphics")]
pub use embedded_graphics::*;

use embedded_hal::delay::DelayNs;

// ---------------------------------------------------------------------------
// Display geometry
// ---------------------------------------------------------------------------

/// Display dimensions in pixels.
///
/// The GC9A01 is fixed at 240×240 panel resolution (Section 1, p.6 of the
/// datasheet) but `DisplaySize` is kept generic so this driver also works
/// with crop windows / sub-screens defined via [`set_window`](Gc9a01::set_window).
#[derive(Debug, Clone, Copy)]
pub struct DisplaySize {
    pub width: u16,
    pub height: u16,
}

impl DisplaySize {
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    /// Native panel resolution: 240 × 240.
    pub const NATIVE: Self = Self::new(240, 240);
}

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Driver errors, generic over interface and reset error types.
#[derive(Debug)]
pub enum DriverError<InterfaceError, ResetError> {
    InterfaceError(InterfaceError),
    ResetError(ResetError),
    InvalidConfiguration(&'static str),
}

/// Convenience alias for results from driver operations.
pub type DriverResult<T, IFACE, RST> =
    Result<T, DriverError<<IFACE as ControllerInterface>::Error, <RST as ResetInterface>::Error>>;

// ---------------------------------------------------------------------------
// Interface traits
// ---------------------------------------------------------------------------

/// Communication interface for the GC9A01 (4-line SPI, 8080-I/II parallel, etc.).
///
/// On 4-line SPI (the typical wiring for most GC9A01 modules) implementations
/// drive a DC pin low for command bytes and high for data, and a CS pin
/// around each transaction. `send_pixels` should send [`commands::RAMWR`]
/// (0x2C) for the first chunk after a fresh window setup, and
/// [`commands::RAMWRC`] (0x3C) for any continuation chunks needed for
/// transport-level chunking (e.g. DMA size limits).
pub trait ControllerInterface {
    type Error;

    /// Send a command byte with no data.
    fn send_command(&mut self, cmd: u8) -> Result<(), Self::Error>;

    /// Send a command byte followed by data parameters.
    fn send_command_with_data(&mut self, cmd: u8, data: &[u8]) -> Result<(), Self::Error>;

    /// Send pixel data to the display RAM.
    ///
    /// Called after [`set_window`](Gc9a01::set_window) has defined the
    /// target region via CASET/RASET. The implementation must send RAMWR
    /// (0x2C) for the first chunk and RAMWRC (0x3C) for subsequent chunks,
    /// handling any transport-level chunking (e.g. DMA size limits).
    fn send_pixels(&mut self, pixels: &[u8]) -> Result<(), Self::Error>;
}

/// Hardware reset control for the GC9A01.
///
/// The Seeed Round Display for XIAO does **not** wire RESX to a host pin;
/// the driver relies on the software-reset path during init. If your panel
/// also lacks a hardware reset line, supply a no-op [`ResetInterface`]
/// implementation (e.g. `Infallible`-erroring `Ok(())`).
pub trait ResetInterface {
    type Error;

    /// Perform the hardware reset sequence.
    ///
    /// Per the GC9A01 datasheet (Section 7, AC characteristics): pull
    /// RESX low for ≥ 10 µs, then high, then wait ≥ 120 ms before
    /// sending commands.
    fn reset(&mut self) -> Result<(), Self::Error>;
}

// ---------------------------------------------------------------------------
// Color mode
// ---------------------------------------------------------------------------

/// Pixel color format for the controller's COLMOD register
/// (Section 6.2.22, p.135 of the datasheet).
pub enum ColorMode {
    /// 16-bit RGB565 (COLMOD parameter 0x55)
    Rgb565,
    /// 18-bit RGB666 (COLMOD parameter 0x66 — chip default)
    Rgb666,
}

impl ColorMode {
    pub const fn bytes_per_pixel(&self) -> usize {
        match self {
            ColorMode::Rgb565 => 2,
            ColorMode::Rgb666 => 3,
        }
    }

    pub const fn colmod_param(&self) -> u8 {
        match self {
            ColorMode::Rgb565 => commands::COLMOD_RGB565,
            ColorMode::Rgb666 => commands::COLMOD_RGB666,
        }
    }
}

// ---------------------------------------------------------------------------
// Driver
// ---------------------------------------------------------------------------

/// Driver for the GC9A01 a-Si TFT-LCD single-chip driver.
///
/// Generic over:
/// - `IFACE`: communication interface ([`ControllerInterface`])
/// - `RST`: reset pin ([`ResetInterface`])
/// - `BUF`: buffer state — `()` for unbuffered (default), or a buffered
///   variant from the `embedded_graphics` module when the feature is enabled.
pub struct Gc9a01<IFACE, RST, BUF = ()>
where
    IFACE: ControllerInterface,
    RST: ResetInterface,
{
    pub(crate) interface: IFACE,
    pub(crate) reset: RST,
    pub(crate) config: DisplaySize,
    #[allow(dead_code)] // typestate parameter; read only by buffered variants
    pub(crate) buffer: BUF,
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

/// Builder for [`Gc9a01`].
///
/// Defaults to an unbuffered instance. With the `embedded-graphics` feature,
/// call `.buffered()`, `.double_buffered()`, or `.unbuffered()` before
/// `.build()` to opt into a `DrawTarget`-capable variant.
pub struct Gc9a01Builder<IFACE, RST, BUF = ()>
where
    IFACE: ControllerInterface,
    RST: ResetInterface,
{
    pub(crate) interface: IFACE,
    pub(crate) reset: RST,
    pub(crate) config: DisplaySize,
    pub(crate) init_commands: Option<&'static [(u8, &'static [u8], u16)]>,
    #[allow(dead_code)] // typestate parameter; read only by buffered variants
    pub(crate) buffer: BUF,
}

impl<IFACE, RST, BUF> Gc9a01Builder<IFACE, RST, BUF>
where
    IFACE: ControllerInterface,
    RST: ResetInterface,
{
    /// Provide a custom init command sequence.
    ///
    /// Each entry is `(command, &data, delay_ms)`. The caller is responsible
    /// for the complete sequence including the [`commands::INREGEN1`] /
    /// [`commands::INREGEN2`] vendor-register gate, gamma blocks, COLMOD,
    /// SLPOUT, and DISPON.
    pub fn with_init_commands(mut self, commands: &'static [(u8, &'static [u8], u16)]) -> Self {
        self.init_commands = Some(commands);
        self
    }
}

impl<IFACE, RST> Gc9a01Builder<IFACE, RST, ()>
where
    IFACE: ControllerInterface,
    RST: ResetInterface,
{
    /// Build an unbuffered driver instance (no `DrawTarget`).
    pub fn build<DELAY>(
        self,
        color: ColorMode,
        delay: &mut DELAY,
    ) -> DriverResult<Gc9a01<IFACE, RST>, IFACE, RST>
    where
        DELAY: DelayNs,
    {
        build_driver(
            self.interface,
            self.reset,
            self.config,
            self.init_commands,
            (),
            delay,
            color,
        )
    }
}

// ---------------------------------------------------------------------------
// Shared init helpers
// ---------------------------------------------------------------------------

/// Internal: construct + init a driver with any buffer type.
pub(crate) fn build_driver<IFACE, RST, BUF, DELAY>(
    interface: IFACE,
    reset: RST,
    config: DisplaySize,
    init_commands: Option<&[(u8, &[u8], u16)]>,
    buffer: BUF,
    delay: &mut DELAY,
    color: ColorMode,
) -> DriverResult<Gc9a01<IFACE, RST, BUF>, IFACE, RST>
where
    IFACE: ControllerInterface,
    RST: ResetInterface,
    DELAY: DelayNs,
{
    let mut driver = Gc9a01 {
        interface,
        reset,
        config,
        buffer,
    };
    driver.hard_reset()?;
    run_init(&mut driver.interface, init_commands, delay, color)
        .map_err(DriverError::InterfaceError)?;
    Ok(driver)
}

fn run_init<IFACE: ControllerInterface, DELAY: DelayNs>(
    interface: &mut IFACE,
    init_commands: Option<&[(u8, &[u8], u16)]>,
    delay: &mut DELAY,
    color: ColorMode,
) -> Result<(), IFACE::Error> {
    if let Some(cmds) = init_commands {
        for &(cmd, data, delay_ms) in cmds {
            if data.is_empty() {
                interface.send_command(cmd)?;
            } else {
                interface.send_command_with_data(cmd, data)?;
            }
            if delay_ms > 0 {
                delay.delay_ms(delay_ms as u32);
            }
        }
    } else {
        // Minimal fallback init (no vendor gamma / power tuning). Most GC9A01
        // modules in the wild need the full vendor sequence to look right —
        // pass it via `with_init_commands(...)` for production use.
        interface.send_command_with_data(commands::COLMOD, &[color.colmod_param()])?;
        delay.delay_ms(5);
        interface.send_command_with_data(commands::MADCTL, &[0x00])?;
        interface.send_command(commands::INVON)?; // GC9A01 panels typically need this
        interface.send_command(commands::SLPOUT)?;
        delay.delay_ms(120);
        interface.send_command(commands::DISPON)?;
        delay.delay_ms(20);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Methods available on ALL variants
// ---------------------------------------------------------------------------

impl<IFACE, RST> Gc9a01<IFACE, RST>
where
    IFACE: ControllerInterface,
    RST: ResetInterface,
{
    /// Create a builder.
    ///
    /// ```ignore
    /// let display = Gc9a01::builder(iface, reset, DisplaySize::NATIVE)
    ///     .with_init_commands(&MY_PANEL_INIT)
    ///     .build(ColorMode::Rgb565, &mut delay)?;
    /// ```
    pub fn builder(
        interface: IFACE,
        reset: RST,
        config: DisplaySize,
    ) -> Gc9a01Builder<IFACE, RST> {
        Gc9a01Builder {
            interface,
            reset,
            config,
            init_commands: None,
            buffer: (),
        }
    }
}

impl<IFACE, RST, BUF> Gc9a01<IFACE, RST, BUF>
where
    IFACE: ControllerInterface,
    RST: ResetInterface,
{
    /// Mutable access to the underlying communication interface.
    pub fn interface_mut(&mut self) -> &mut IFACE {
        &mut self.interface
    }

    /// Hardware reset via the [`ResetInterface`].
    pub fn hard_reset(&mut self) -> DriverResult<(), IFACE, RST> {
        self.reset.reset().map_err(DriverError::ResetError)
    }

    /// Send a command with no data.
    pub fn send_command(&mut self, cmd: u8) -> DriverResult<(), IFACE, RST> {
        self.interface
            .send_command(cmd)
            .map_err(DriverError::InterfaceError)
    }

    /// Send a command with data parameters.
    pub fn send_command_with_data(
        &mut self,
        cmd: u8,
        data: &[u8],
    ) -> DriverResult<(), IFACE, RST> {
        self.interface
            .send_command_with_data(cmd, data)
            .map_err(DriverError::InterfaceError)
    }

    /// Send pixel data to the display.
    pub fn send_pixels(&mut self, pixels: &[u8]) -> DriverResult<(), IFACE, RST> {
        self.interface
            .send_pixels(pixels)
            .map_err(DriverError::InterfaceError)
    }

    /// Set the active drawing window (CASET + RASET).
    pub fn set_window(
        &mut self,
        x_start: u16,
        y_start: u16,
        x_end: u16,
        y_end: u16,
    ) -> DriverResult<(), IFACE, RST> {
        self.send_command_with_data(
            commands::CASET,
            &[
                (x_start >> 8) as u8,
                (x_start & 0xFF) as u8,
                (x_end >> 8) as u8,
                (x_end & 0xFF) as u8,
            ],
        )?;
        self.send_command_with_data(
            commands::RASET,
            &[
                (y_start >> 8) as u8,
                (y_start & 0xFF) as u8,
                (y_end >> 8) as u8,
                (y_end & 0xFF) as u8,
            ],
        )
    }

    /// Convenience: set window to full display and send pixels.
    pub fn flush_pixels(&mut self, pixels: &[u8]) -> DriverResult<(), IFACE, RST> {
        self.set_window(0, 0, self.config.width - 1, self.config.height - 1)?;
        self.send_pixels(pixels)
    }

    /// Enter sleep mode.
    pub fn sleep_in<DELAY>(&mut self, delay: &mut DELAY) -> DriverResult<(), IFACE, RST>
    where
        DELAY: DelayNs,
    {
        self.send_command(commands::SLPIN)?;
        delay.delay_ms(5);
        Ok(())
    }

    /// Exit sleep mode.
    pub fn sleep_out<DELAY>(&mut self, delay: &mut DELAY) -> DriverResult<(), IFACE, RST>
    where
        DELAY: DelayNs,
    {
        self.send_command(commands::SLPOUT)?;
        delay.delay_ms(120);
        Ok(())
    }

    /// Turn display off.
    pub fn display_off(&mut self) -> DriverResult<(), IFACE, RST> {
        self.send_command(commands::DISPOFF)
    }

    /// Turn display on.
    pub fn display_on(&mut self) -> DriverResult<(), IFACE, RST> {
        self.send_command(commands::DISPON)
    }

    /// Set MADCTL (orientation, RGB/BGR order, scan direction).
    /// See [`commands::madctl`] for bit constants.
    pub fn set_madctl(&mut self, value: u8) -> DriverResult<(), IFACE, RST> {
        self.send_command_with_data(commands::MADCTL, &[value])
    }

    /// Set display brightness (0x00-0xFF).
    pub fn set_brightness(&mut self, value: u8) -> DriverResult<(), IFACE, RST> {
        self.send_command_with_data(commands::WRDISBV, &[value])
    }

    /// Open the vendor (Level 3) command gate. Must be called before any
    /// of the F0/F1/F2/F3 (gamma) or C1/C3/C4/C9/A7 (power) commands. See
    /// Section 6.4.8 / 6.4.9 of the datasheet.
    pub fn open_vendor_gate(&mut self) -> DriverResult<(), IFACE, RST> {
        self.send_command(commands::INREGEN1)?;
        self.send_command(commands::INREGEN2)
    }

    /// Get the configured display size.
    pub fn size(&self) -> DisplaySize {
        self.config
    }
}
