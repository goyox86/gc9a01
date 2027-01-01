//! # GC9A01A Driver Crate
//!
//! An `embedded-graphics` compatible driver for the GalaxyCore GC9A01A TFT-LCD
//! display controller (240x240, 262K color).
//!
//! The driver is generic over the communication interface and reset pin,
//! allowing it to work with SPI or any other bus by implementing
//! [`ControllerInterface`] and [`ResetInterface`].
//!
//! ## Buffering modes
//!
//! Without a mode, the builder makes a driver without `embedded-graphics`
//! drawing. Three modes add it, with the `embedded-graphics` feature (default):
//!
//! | Mode | Type | RAM | `DrawTarget` | Flush |
//! |------|------|-----|-------------|-------|
//! | None | `Gc9a01<I, R>` | 0 | No | `send_pixels()` |
//! | Unbuffered | `Gc9a01<I, R, Unbuffered<C>>` | 1 row | Yes (fallible) | Each draw -> HW |
//! | **Single-buffered** | `Gc9a01<I, R, Buffered<C>>` | 1x FB | Yes (infallible) | `flush()` (dirty-aware) |
//! | **Double-buffered** | `Gc9a01<I, R, DoubleBuffered<C>>` | 2x FB | Yes (infallible) | `swap_buffers()` + `flush_front()` |
//!
//! ## Single-buffered with dirty tracking
//!
//! The recommended mode for most applications. All `DrawTarget` operations
//! automatically track the rectangle they modified. `flush()`
//! sends only that rectangle, widened by up to 3 pixels a side so that its rows
//! are whole 32-bit words, with no allocation: one slice when it spans
//! whole rows, otherwise its rows gathered a few at a time.
//! If nothing changed, `flush()` is a no-op.
//!
//! ```ignore
//! let mut display = Gc9a01::builder(iface, reset, size)
//!     .with_init_commands(PANEL_INIT)
//!     .buffered::<Rgb565>(Framebuffer::heap::<FB_SIZE>())
//!     .build(ColorMode::Rgb565, &mut delay)?;
//!
//! Circle::new(Point::new(100, 100), 50)
//!     .into_styled(PrimitiveStyle::with_fill(Rgb565::RED))
//!     .draw(&mut display)
//!     .unwrap(); // cannot fail
//! display.flush()?;  // sends only the affected rectangle
//! ```
//!
//! ## Init commands
//!
//! The default sequence leaves the vendor settings, such as gamma and voltages,
//! at their reset values. Pass your panel's with
//! [`with_init_commands`](Gc9a01Builder::with_init_commands). The controller
//! accepts them only after [`INREGEN1`](commands::INREGEN1) and
//! [`INREGEN2`](commands::INREGEN2).
//!
//! ## Platform access
//!
//! [`interface_mut()`](Gc9a01::interface_mut) exposes the underlying
//! [`ControllerInterface`] for platform-specific operations (e.g.
//! non-blocking DMA flush) that go beyond the trait's synchronous API.
//!
//! See [`commands`] for the register set from the datasheet.

#![no_std]
#![warn(missing_docs)]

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
/// The display starts at the controller's column 0 and row 0. There is no
/// offset for smaller panels wired to the middle of its columns.
#[derive(Debug, Clone, Copy)]
pub struct DisplaySize {
    /// Pixels per row.
    pub width: u16,
    /// Number of rows.
    pub height: u16,
}

impl DisplaySize {
    /// A display of `width` by `height` pixels.
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    /// All of the controller's 240x240 pixels.
    pub const NATIVE: Self = Self::new(240, 240);
}

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

/// Driver errors, generic over interface and reset error types.
#[derive(Debug)]
pub enum DriverError<InterfaceError, ResetError> {
    /// The [`ControllerInterface`] failed.
    InterfaceError(InterfaceError),
    /// The [`ResetInterface`] failed.
    ResetError(ResetError),
    /// The settings do not fit together; the text says why.
    InvalidConfiguration(&'static str),
}

/// Convenience alias for results from driver operations.
pub type DriverResult<T, IFACE, RST> =
    Result<T, DriverError<<IFACE as ControllerInterface>::Error, <RST as ResetInterface>::Error>>;

// ---------------------------------------------------------------------------
// Interface traits
// ---------------------------------------------------------------------------

/// Communication interface for the GC9A01A (SPI, parallel, etc.).
pub trait ControllerInterface {
    /// What a failed transfer returns.
    type Error;

    /// Send a command byte with no data.
    fn send_command(&mut self, cmd: u8) -> Result<(), Self::Error>;

    /// Send a command byte followed by data parameters.
    fn send_command_with_data(&mut self, cmd: u8, data: &[u8]) -> Result<(), Self::Error>;

    /// Send pixel data to the display RAM.
    ///
    /// Called after `set_window()` has defined the target region via CASET/RASET.
    /// One window's pixels may arrive over several calls: a flush of part of
    /// each row makes many. The implementation must send RAMWR (0x2C) only for
    /// the first pixels after a command, as it goes back to the window's start,
    /// and continue from there in later chunks and calls. Raising CS between
    /// bytes only pauses the write. It also handles any transport-level
    /// chunking (e.g. DMA size limits).
    fn send_pixels(&mut self, pixels: &[u8]) -> Result<(), Self::Error>;
}

/// A [`ControllerInterface`] that can also send without blocking, such as over DMA.
///
/// The methods do what their blocking counterparts do. Like there, D/CX may only
/// change once the bus has sent everything before, also after a future was
/// dropped early.
pub trait AsyncControllerInterface: ControllerInterface {
    /// Send a command byte followed by data parameters.
    fn send_command_with_data_async(
        &mut self,
        cmd: u8,
        data: &[u8],
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Send pixel data to the display RAM, with RAMWR (0x2C) only before the
    /// first pixels after a command.
    fn send_pixels_async(&mut self, pixels: &[u8])
    -> impl Future<Output = Result<(), Self::Error>>;
}

/// Hardware reset control for the GC9A01A.
pub trait ResetInterface {
    /// What a failed reset returns.
    type Error;

    /// Perform the hardware reset sequence.
    ///
    /// Pull RESX low for at least 10 µs, then high, then wait 120 ms. For
    /// boards that do not connect it, do nothing.
    fn reset(&mut self) -> Result<(), Self::Error>;
}

// ---------------------------------------------------------------------------
// Color mode
// ---------------------------------------------------------------------------

/// Pixel color format for the controller's COLMOD register.
pub enum ColorMode {
    /// 16-bit RGB565 (COLMOD 0x55)
    Rgb565,
    /// 18-bit RGB666 (COLMOD 0x66)
    Rgb666,
}

impl ColorMode {
    /// Bytes each pixel takes on the bus and in a framebuffer.
    pub const fn bytes_per_pixel(&self) -> usize {
        match self {
            ColorMode::Rgb565 => 2,
            ColorMode::Rgb666 => 3,
        }
    }

    /// The parameter for [`COLMOD`](commands::COLMOD).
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

/// Driver for the GC9A01A TFT-LCD display controller.
///
/// Generic over:
/// - `IFACE`: communication interface ([`ControllerInterface`])
/// - `RST`: reset pin ([`ResetInterface`])
/// - `BUF`: `()` for no drawing (default), or `Unbuffered`, `Buffered` or
///   `DoubleBuffered`, with the `embedded-graphics` feature.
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
/// Makes a driver without `embedded-graphics` drawing, unless you call
/// `.buffered()`, `.double_buffered()` or `.unbuffered()` before `.build()`.
/// These need the `embedded-graphics` feature.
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
    /// for the complete sequence including sleep-out, COLMOD, and display-on;
    /// the color mode passed to `build()` is not sent.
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
    /// Build a driver without `embedded-graphics` drawing.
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
        interface.send_command_with_data(commands::COLMOD, &[color.colmod_param()])?;
        interface.send_command_with_data(commands::MADCTL, &[0x00])?;
        interface.send_command(commands::INVON)?;
        interface.send_command(commands::SLPOUT)?;
        delay.delay_ms(120);
        interface.send_command(commands::DISPON)?;
        delay.delay_ms(20);
    }
    Ok(())
}

/// The commands that set a window, with their parameters.
pub(crate) fn window_commands(
    x_start: u16,
    y_start: u16,
    x_end: u16,
    y_end: u16,
) -> [(u8, [u8; 4]); 2] {
    let range = |start: u16, end: u16| {
        let ([a, b], [c, d]) = (start.to_be_bytes(), end.to_be_bytes());
        [a, b, c, d]
    };
    [
        (commands::CASET, range(x_start, x_end)),
        (commands::RASET, range(y_start, y_end)),
    ]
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
    /// let display = Gc9a01::builder(iface, reset, size)
    ///     .build(ColorMode::Rgb565, &mut delay)?;
    /// ```
    pub fn builder(interface: IFACE, reset: RST, config: DisplaySize) -> Gc9a01Builder<IFACE, RST> {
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
    pub fn send_command_with_data(&mut self, cmd: u8, data: &[u8]) -> DriverResult<(), IFACE, RST> {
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
        for (cmd, range) in window_commands(x_start, y_start, x_end, y_end) {
            self.send_command_with_data(cmd, &range)?;
        }
        Ok(())
    }

    /// Convenience: set window to full display and send pixels.
    pub fn flush_pixels(&mut self, pixels: &[u8]) -> DriverResult<(), IFACE, RST> {
        self.set_window(0, 0, self.config.width - 1, self.config.height - 1)?;
        self.send_pixels(pixels)
    }

    /// Enter sleep mode, and wait the 5 ms the next command needs.
    ///
    /// Wait 120 ms before [`sleep_out`](Self::sleep_out).
    pub fn sleep_in<DELAY>(&mut self, delay: &mut DELAY) -> DriverResult<(), IFACE, RST>
    where
        DELAY: DelayNs,
    {
        self.send_command(commands::SLPIN)?;
        delay.delay_ms(5);
        Ok(())
    }

    /// Exit sleep mode, and wait the 120 ms that [`sleep_in`](Self::sleep_in)
    /// needs.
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

    /// Set MADCTL (orientation, RGB/BGR order, scan direction), from the bits in
    /// [`commands::madctl`].
    pub fn set_madctl(&mut self, value: u8) -> DriverResult<(), IFACE, RST> {
        self.send_command_with_data(commands::MADCTL, &[value])
    }

    /// Set the brightness (0x00-0xFF) of a backlight the controller drives.
    ///
    /// [`WRCTRLD`](commands::WRCTRLD) turns that control on. It is off after a
    /// reset.
    pub fn set_brightness(&mut self, value: u8) -> DriverResult<(), IFACE, RST> {
        self.send_command_with_data(commands::WRDISBV, &[value])
    }

    /// Let the controller accept the vendor commands, from
    /// [`PWCTRL7`](commands::PWCTRL7) to [`SET_GAMMA4`](commands::SET_GAMMA4).
    /// Only a reset ends this.
    pub fn open_vendor_gate(&mut self) -> DriverResult<(), IFACE, RST> {
        self.send_command(commands::INREGEN1)?;
        self.send_command(commands::INREGEN2)
    }

    /// Get the configured display size.
    pub fn size(&self) -> DisplaySize {
        self.config
    }
}
