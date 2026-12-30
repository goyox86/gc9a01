//! GC9A01A command set.
//!
//! Reference: GC9A01 Datasheet V1.0 Preliminary, GalaxyCore, 2019/07/02.
//!
//! Section and page numbers are the datasheet's. Level 1 commands (standard MIPI
//! DCS) are in section 6.2, level 2 in 6.3 and level 3, the vendor commands, in
//! 6.4. The controller accepts level 3 commands only after [`INREGEN1`] and
//! [`INREGEN2`].

// ---------------------------------------------------------------------------
// Read commands (Section 6.2.x — host reads back from GRAM/registers)
// ---------------------------------------------------------------------------

/// Read Display Identification Information (Section 6.2.1, p.97)
pub const RDDID: u8 = 0x04;

/// Read Display Status (Section 6.2.2, p.99)
pub const RDDST: u8 = 0x09;

/// Read ID1 — manufacturer ID (Section 6.2.28, p.147)
pub const RDID1: u8 = 0xDA;

/// Read ID2 — driver version ID (Section 6.2.29, p.149)
pub const RDID2: u8 = 0xDB;

/// Read ID3 — driver ID (Section 6.2.30, p.151)
pub const RDID3: u8 = 0xDC;

// ---------------------------------------------------------------------------
// Power / sleep control (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Enter Sleep Mode (Section 6.2.3, p.101). Wait 5 ms before the next command, or
/// 120 ms before [`SLPOUT`].
pub const SLPIN: u8 = 0x10;

/// Sleep Out Mode (Section 6.2.4, p.103). Wait 5 ms before the next command, or
/// 120 ms before [`SLPIN`].
pub const SLPOUT: u8 = 0x11;

/// Partial Mode ON (Section 6.2.5, p.105)
pub const PTLON: u8 = 0x12;

/// Normal Display Mode ON (Section 6.2.6, p.106)
pub const NORON: u8 = 0x13;

// ---------------------------------------------------------------------------
// Display state (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Display Inversion OFF (Section 6.2.7, p.107)
pub const INVOFF: u8 = 0x20;

/// Display Inversion ON (Section 6.2.8, p.108)
pub const INVON: u8 = 0x21;

/// Display OFF (Section 6.2.9, p.109)
pub const DISPOFF: u8 = 0x28;

/// Display ON (Section 6.2.10, p.110)
pub const DISPON: u8 = 0x29;

/// Idle Mode OFF (Section 6.2.20, p.132)
pub const IDMOFF: u8 = 0x38;

/// Idle Mode ON (Section 6.2.21, p.133)
pub const IDMON: u8 = 0x39;

// ---------------------------------------------------------------------------
// Address / window setup (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Column Address Set / CASET (Section 6.2.11, p.111).
/// Parameters: `SC[15:8]`, `SC[7:0]`, `EC[15:8]`, `EC[7:0]` (start and end
/// column, 0 to 239).
pub const CASET: u8 = 0x2A;

/// Page (Row) Address Set / RASET (Section 6.2.12, p.113).
/// Parameters: `SP[15:8]`, `SP[7:0]`, `EP[15:8]`, `EP[7:0]` (start and end
/// row, 0 to 239).
pub const RASET: u8 = 0x2B;

/// Memory Write / RAMWR (Section 6.2.13, p.115). Pixel data follows.
pub const RAMWR: u8 = 0x2C;

/// Write Memory Continue / RAMWRC (Section 6.2.23, p.137). Continues a
/// burst started by [`RAMWR`]; preserves the active CASET/RASET window.
pub const RAMWRC: u8 = 0x3C;

/// Partial Area (Section 6.2.14, p.117).
/// Parameters: `SR[15:8]`, `SR[7:0]`, `ER[15:8]`, `ER[7:0]`.
pub const PTLAR: u8 = 0x30;

/// Vertical Scrolling Definition (Section 6.2.15, p.120).
/// Parameters: `TFA[15:8]`, `TFA[7:0]`, `VSA[15:8]`, `VSA[7:0]` (lines in the top
/// fixed area and in the scroll area).
pub const VSCRDEF: u8 = 0x33;

/// Vertical Scrolling Start Address (Section 6.2.19, p.130).
pub const VSCRSADD: u8 = 0x37;

// ---------------------------------------------------------------------------
// Tearing effect (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Tearing Effect Line OFF (Section 6.2.16, p.124)
pub const TEOFF: u8 = 0x34;

/// Tearing Effect Line ON (Section 6.2.17, p.125).
/// 1 parameter (M): bit 0 selects v-blank only (0) or v-blank + h-blank (1).
pub const TEON: u8 = 0x35;

/// Set Tear Scanline (Section 6.2.24, p.140).
/// 2 parameters: `STS[8]`, `STS[7:0]`.
pub const TEARSET: u8 = 0x44;

/// Get Scanline (Section 6.2.25, p.142). Read-only.
pub const GETSCAN: u8 = 0x45;

// ---------------------------------------------------------------------------
// Format / orientation (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Memory Access Control / MADCTL (Section 6.2.18, p.127).
/// 1 parameter, the scan direction and color order; see [`madctl`]:
///
/// | Bit | Field | Meaning |
/// |-----|-------|---------|
/// | 7 | MY  | Row address order (0 = top→bottom) |
/// | 6 | MX  | Column address order (0 = left→right) |
/// | 5 | MV  | Row/column exchange (0 = normal) |
/// | 4 | ML  | Vertical refresh order |
/// | 3 | BGR | Color filter of the panel (0 = RGB, 1 = BGR) |
/// | 2 | MH  | Horizontal refresh order |
/// | 1-0 | — | 0 |
pub const MADCTL: u8 = 0x36;

/// Bits of the [`MADCTL`] parameter (Section 6.2.18, p.127).
pub mod madctl {
    /// Row address order
    pub const MY: u8 = 0x80;
    /// Column address order
    pub const MX: u8 = 0x40;
    /// Row and column exchange
    pub const MV: u8 = 0x20;
    /// Vertical refresh order
    pub const ML: u8 = 0x10;
    /// For a panel with a BGR color filter
    pub const BGR: u8 = 0x08;
    /// Horizontal refresh order
    pub const MH: u8 = 0x04;
}

/// Pixel Format Set / COLMOD (Section 6.2.22, p.135).
/// 1 parameter: `DPI[2:0]` in bits 6-4 for the RGB interface and `DBI[2:0]` in
/// bits 2-0 for the others. See [`COLMOD_RGB565`] and [`COLMOD_RGB666`].
pub const COLMOD: u8 = 0x3A;

/// [`COLMOD`] parameter for 16 bits per pixel
pub const COLMOD_RGB565: u8 = 0x55;

/// [`COLMOD`] parameter for 18 bits per pixel, the value after a reset
pub const COLMOD_RGB666: u8 = 0x66;

// ---------------------------------------------------------------------------
// Brightness / control (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Write Display Brightness / WRDISBV (Section 6.2.26, p.143).
/// 1 parameter: `DBV[7:0]`. It has no effect until [`WRCTRLD`] turns brightness
/// control on.
pub const WRDISBV: u8 = 0x51;

/// Write CTRL Display / WRCTRLD (Section 6.2.27, p.145).
/// 1 parameter: BCTRL (0x20), brightness control; DD (0x08), dimming; BL (0x04),
/// backlight.
pub const WRCTRLD: u8 = 0x53;

// ---------------------------------------------------------------------------
// Extended Command Set (Section 6.3 — Level 2 commands, p.153–163)
// ---------------------------------------------------------------------------

/// RGB Interface Signal Control (Section 6.3.1, p.153).
/// 1 parameter: `RCM[1:0]`, VSPL, HSPL, DPL, EPL.
pub const RGBCTRL: u8 = 0xB0;

/// Blanking Porch Control / PORCTRL (Section 6.3.2, p.156).
/// 3 parameters: `VFP[6:0]`, `VBP[6:0]` and `HBP[4:0]`, which must be sent but has
/// no effect.
pub const PORCTRL: u8 = 0xB5;

/// Display Function Control / DFC (Section 6.3.3, p.158).
/// Parameters: a first byte that has no effect, then GS (0x40) and SS (0x20), then
/// `NL[5:0]`.
pub const DFC: u8 = 0xB6;

/// Tearing Effect Control (Section 6.3.4, p.161).
/// 1 parameter: `te_pol`, `te_width[6:0]`.
pub const TECTRL: u8 = 0xBA;

/// Interface Control / IFCTRL (Section 6.3.5, p.163).
/// 1 parameter: `DM[1:0]`, RM, RIM, with 0xC0 for the upper bits.
pub const IFCTRL: u8 = 0xF6;

// ---------------------------------------------------------------------------
// Inter Command Set (Section 6.4 — Level 3 commands, p.164–180)
//
// Accepted only after INREGEN1 (0xFE) and then INREGEN2 (0xEF).
// ---------------------------------------------------------------------------

/// Power Control 1 (Section 6.4.3, p.167).
/// 1 parameter: VCIRE (0x02), to use the external reference voltage.
pub const PWCTRL1: u8 = 0xC1;

/// Power Control 7, the VCORE voltage (Section 6.4.7, p.171).
/// 1 parameter: `vdd_ad[3:0]`, with 0x40 for the upper bits. 0x48 after a reset.
pub const PWCTRL7: u8 = 0xA7;

/// Power Control 2, the VREG1A and VREG1B voltages (Section 6.4.4, p.168).
/// 1 parameter: `vreg1_vbp_d[6:0]`, 0x3C after a reset.
pub const PWCTRL2: u8 = 0xC3;

/// Power Control 3, the VREG2A and VREG2B voltages (Section 6.4.5, p.169).
/// 1 parameter: `vreg1_vbn_d[6:0]`, 0x3C after a reset.
pub const PWCTRL3: u8 = 0xC4;

/// Power Control 4, the VREG1A and VREG2A voltages (Section 6.4.6, p.170).
/// 1 parameter: `vrh[5:0]`, 0x28 after a reset.
pub const PWCTRL4: u8 = 0xC9;

/// Frame Rate (Section 6.4.1, p.164).
/// The first parameter has the inversion mode, `DINV`, in its upper bits.
pub const FRMCTR1: u8 = 0xE8;

/// SPI 2-data control (Section 6.4.2, p.166).
/// 1 parameter: `2data_en`, `2data_mdt[2:0]`.
pub const SPI2EN: u8 = 0xE9;

/// Charge Pump Frequency Control (Section 6.1, p.95).
/// 3 parameters: the clocks of AVDD and AVEE, VCL, and VGH and VGL.
pub const CHGPUMP: u8 = 0xEC;

/// Inter Register Enable 1 (Section 6.4.8, p.172). No parameters.
/// Send it and then [`INREGEN2`] before any level 3 command. Only a reset ends
/// this.
pub const INREGEN1: u8 = 0xFE;

/// Inter Register Enable 2 (Section 6.4.9, p.173). No parameters.
/// Send it right after [`INREGEN1`].
pub const INREGEN2: u8 = 0xEF;

/// SET_GAMMA1 — gamma correction set 1 (Section 6.4.10, p.174). 6 parameters.
pub const SET_GAMMA1: u8 = 0xF0;

/// SET_GAMMA2 — gamma correction set 2 (Section 6.4.11, p.176). 6 parameters.
pub const SET_GAMMA2: u8 = 0xF1;

/// SET_GAMMA3 — gamma correction set 3 (Section 6.4.12, p.178). 6 parameters.
pub const SET_GAMMA3: u8 = 0xF2;

/// SET_GAMMA4 — gamma correction set 4 (Section 6.4.13, p.180). 6 parameters.
pub const SET_GAMMA4: u8 = 0xF3;

// ---------------------------------------------------------------------------
// Misc
// ---------------------------------------------------------------------------

/// No Operation. Not in the datasheet.
pub const NOP: u8 = 0x00;
