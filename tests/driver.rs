#![cfg(feature = "embedded-graphics")]

extern crate alloc;

use embedded_graphics::pixelcolor::{Gray8, Rgb565, Rgb888};
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use gc9a01::{
    ColorMode, ControllerInterface, DisplaySize, Framebuffer, Gc9a01, Gc9a01Color, ResetInterface,
};
use std::cell::RefCell;

// ---------------------------------------------------------------------------
// Mock interface that records all commands sent
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Call {
    Command(u8),
    CommandWithData(u8, Vec<u8>),
    Pixels(Vec<u8>),
}

/// Shared call log so we can inspect it after the driver takes ownership.
type CallLog = std::rc::Rc<RefCell<Vec<Call>>>;

struct MockInterface {
    calls: CallLog,
}

impl MockInterface {
    fn new() -> Self {
        Self {
            calls: std::rc::Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn with_log(log: &CallLog) -> Self {
        Self {
            calls: std::rc::Rc::clone(log),
        }
    }
}

impl ControllerInterface for MockInterface {
    type Error = ();

    fn send_command(&mut self, cmd: u8) -> Result<(), ()> {
        self.calls.borrow_mut().push(Call::Command(cmd));
        Ok(())
    }

    fn send_command_with_data(&mut self, cmd: u8, data: &[u8]) -> Result<(), ()> {
        self.calls
            .borrow_mut()
            .push(Call::CommandWithData(cmd, data.to_vec()));
        Ok(())
    }

    fn send_pixels(&mut self, pixels: &[u8]) -> Result<(), ()> {
        self.calls.borrow_mut().push(Call::Pixels(pixels.to_vec()));
        Ok(())
    }
}

struct MockReset;

impl ResetInterface for MockReset {
    type Error = ();

    fn reset(&mut self) -> Result<(), ()> {
        Ok(())
    }
}

struct NoDelay;

impl embedded_hal::delay::DelayNs for NoDelay {
    fn delay_ns(&mut self, _ns: u32) {}
}

/// An 8x6 buffered display and its call log, cleared after init.
fn buffered_8x6() -> (
    Gc9a01<MockInterface, MockReset, gc9a01::Buffered<Rgb565>>,
    CallLog,
) {
    let log: CallLog = std::rc::Rc::new(RefCell::new(Vec::new()));
    let display = Gc9a01::builder(
        MockInterface::with_log(&log),
        MockReset,
        DisplaySize::new(8, 6),
    )
    .buffered::<Rgb565>(Framebuffer::heap::<{ 8 * 6 * 2 }>())
    .build(ColorMode::Rgb565, &mut NoDelay)
    .unwrap();
    log.borrow_mut().clear();
    (display, log)
}

/// The window commands for columns `x0..=x1` and rows `y0..=y1`.
fn window(x0: u8, x1: u8, y0: u8, y1: u8) -> [Call; 2] {
    [
        Call::CommandWithData(0x2A, vec![0, x0, 0, x1]),
        Call::CommandWithData(0x2B, vec![0, y0, 0, y1]),
    ]
}

// ---------------------------------------------------------------------------
// Drawing past the left and top edges
// ---------------------------------------------------------------------------

/// 5x5 areas with nothing on an 8x6 display, one past each edge, and an
/// empty one on it.
fn invisible_areas() -> [Rectangle; 5] {
    let size = Size::new(5, 5);
    [
        Rectangle::new(Point::new(-10, 1), size),
        Rectangle::new(Point::new(1, -10), size),
        Rectangle::new(Point::new(10, 1), size),
        Rectangle::new(Point::new(1, 10), size),
        Rectangle::new(Point::zero(), Size::zero()),
    ]
}

fn double_buffered_8x6() -> Gc9a01<MockInterface, MockReset, gc9a01::DoubleBuffered<Rgb565>> {
    Gc9a01::builder(MockInterface::new(), MockReset, DisplaySize::new(8, 6))
        .double_buffered::<Rgb565>(
            Framebuffer::heap::<{ 8 * 6 * 2 }>(),
            Framebuffer::heap::<{ 8 * 6 * 2 }>(),
        )
        .build(ColorMode::Rgb565, &mut NoDelay)
        .unwrap()
}

#[test]
fn buffered_fill_solid_ignores_invisible_areas() {
    for area in invisible_areas() {
        let (mut display, _) = buffered_8x6();
        display.fill_solid(&area, Rgb565::RED).unwrap();
        assert!(display.is_clean(), "{area:?}");
        assert!(display.framebuffer().iter().all(|&b| b == 0), "{area:?}");
    }
}

#[test]
fn double_buffered_fill_solid_ignores_invisible_areas() {
    for area in invisible_areas() {
        let mut display = double_buffered_8x6();
        display.fill_solid(&area, Rgb565::RED).unwrap();
        assert!(
            display.back_buffer_mut().iter().all(|&b| b == 0),
            "{area:?}"
        );
    }
}

#[test]
fn unbuffered_fill_solid_ignores_invisible_areas() {
    for area in invisible_areas() {
        let log = CallLog::default();
        let mut display = Gc9a01::builder(
            MockInterface::with_log(&log),
            MockReset,
            DisplaySize::new(8, 6),
        )
        .unbuffered::<Rgb565>()
        .build(ColorMode::Rgb565, &mut NoDelay)
        .unwrap();
        log.borrow_mut().clear();
        display.fill_solid(&area, Rgb565::RED).unwrap();
        assert!(log.borrow().is_empty(), "{area:?}");
    }
}

#[test]
fn double_buffered_fill_contiguous_ignores_invisible_areas() {
    for area in invisible_areas() {
        let mut display = double_buffered_8x6();
        display.fill_contiguous(&area, [Rgb565::RED; 25]).unwrap();
        assert!(
            display.back_buffer_mut().iter().all(|&b| b == 0),
            "{area:?}"
        );
    }
}

#[test]
fn double_buffered_fill_contiguous_clips_to_the_display() {
    // Hangs over each corner in turn; every source pixel is distinct.
    for top_left in [
        Point::new(-2, -3),
        Point::new(5, -3),
        Point::new(-2, 3),
        Point::new(5, 3),
    ] {
        let area = Rectangle::new(top_left, Size::new(5, 5));
        let color = |i: usize| Rgb565::new(i as u8 + 1, 0, 0);
        let mut want = [0u8; 8 * 6 * 2];
        for (i, p) in area.points().enumerate() {
            if (0..8).contains(&p.x) && (0..6).contains(&p.y) {
                let at = (p.y * 8 + p.x) as usize * 2;
                color(i).encode(&mut want[at..at + 2]);
            }
        }
        let mut display = double_buffered_8x6();
        display.fill_contiguous(&area, (0..25).map(color)).unwrap();
        assert_eq!(display.back_buffer_mut(), want, "{area:?}");
    }
}

// ---------------------------------------------------------------------------
// Configurations build() must reject
// ---------------------------------------------------------------------------

/// Asserts that a build fails as misconfigured, before touching the panel.
macro_rules! assert_rejected {
    ($mode:expr, $($buffering:tt)*) => {{
        let log = CallLog::default();
        let result = Gc9a01::builder(
            MockInterface::with_log(&log),
            MockReset,
            DisplaySize::new(8, 6),
        )
        .$($buffering)*
        .build($mode, &mut NoDelay);
        assert!(matches!(
            result,
            Err(gc9a01::DriverError::InvalidConfiguration(_))
        ));
        assert!(log.borrow().is_empty());
    }};
}

#[test]
fn build_rejects_a_color_the_color_mode_does_not_match() {
    // Big enough for any format, so only the color can be at fault.
    const FB: usize = 8 * 6 * 3;
    macro_rules! every_buffering {
        ($color:ty, $mode:expr) => {
            assert_rejected!($mode, unbuffered::<$color>());
            assert_rejected!($mode, buffered::<$color>(Framebuffer::heap::<FB>()));
            assert_rejected!(
                $mode,
                double_buffered::<$color>(Framebuffer::heap::<FB>(), Framebuffer::heap::<FB>())
            );
        };
    }
    // The controller has no one-byte pixel format.
    every_buffering!(Gray8, ColorMode::Rgb565);
    every_buffering!(Gray8, ColorMode::Rgb666);
    every_buffering!(Rgb888, ColorMode::Rgb565);
    every_buffering!(Rgb565, ColorMode::Rgb666);
}

#[test]
fn build_rejects_a_framebuffer_smaller_than_the_display() {
    const FB: usize = 8 * 6 * 2;
    const SHORT: usize = FB - 1;
    let mode = || ColorMode::Rgb565;
    assert_rejected!(mode(), buffered::<Rgb565>(Framebuffer::heap::<SHORT>()));
    assert_rejected!(
        mode(),
        double_buffered::<Rgb565>(Framebuffer::heap::<SHORT>(), Framebuffer::heap::<FB>())
    );
    assert_rejected!(
        mode(),
        double_buffered::<Rgb565>(Framebuffer::heap::<FB>(), Framebuffer::heap::<SHORT>())
    );
}

// ---------------------------------------------------------------------------
// Rows and framebuffers past the display
// ---------------------------------------------------------------------------

#[test]
fn mark_dirty_ignores_rows_past_the_display() {
    let (mut display, log) = buffered_8x6();
    display.mark_dirty(6, 9);
    display.mark_dirty(500, 600);
    assert!(display.is_clean());
    display.flush().unwrap();
    assert!(log.borrow().is_empty());
}

#[test]
fn mark_dirty_clips_to_the_last_row() {
    let (mut display, log) = buffered_8x6();
    display.mark_dirty(4, u16::MAX);
    display.flush().unwrap();
    let calls = log.borrow();
    assert_eq!(calls[..2], window(0, 7, 4, 5));
    assert!(matches!(&calls[2], Call::Pixels(p) if p.len() == 2 * 8 * 2));
}

#[test]
fn mark_dirty_ignores_an_empty_band() {
    let (mut display, log) = buffered_8x6();
    display.mark_dirty(3, 2);
    assert!(display.is_clean());
    // Nor does it stretch what is already marked.
    display.mark_dirty(4, 5);
    display.mark_dirty(1, 0);
    display.flush().unwrap();
    assert_eq!(log.borrow()[..2], window(0, 7, 4, 5));
}

#[test]
fn whole_frame_flushes_send_one_frame_of_a_larger_framebuffer() {
    const FRAME: usize = 8 * 6 * 2;
    const BIG: usize = FRAME + 32;
    let size = DisplaySize::new(8, 6);
    let sent = |log: &CallLog| -> usize {
        let calls = log.take();
        calls
            .iter()
            .map(|c| if let Call::Pixels(p) = c { p.len() } else { 0 })
            .sum()
    };

    let log = CallLog::default();
    let mut display = Gc9a01::builder(MockInterface::with_log(&log), MockReset, size)
        .buffered::<Rgb565>(Framebuffer::heap::<BIG>())
        .build(ColorMode::Rgb565, &mut NoDelay)
        .unwrap();
    display.full_flush().unwrap();
    assert_eq!(sent(&log), FRAME);

    let log = CallLog::default();
    let mut display = Gc9a01::builder(MockInterface::with_log(&log), MockReset, size)
        .double_buffered::<Rgb565>(Framebuffer::heap::<BIG>(), Framebuffer::heap::<BIG>())
        .build(ColorMode::Rgb565, &mut NoDelay)
        .unwrap();
    display.flush().unwrap();
    assert_eq!(sent(&log), FRAME);
    display.flush_front().unwrap();
    assert_eq!(sent(&log), FRAME);
}
