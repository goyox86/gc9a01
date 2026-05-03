// GC9A01A Command Set
// Reference: GC9A01 Datasheet V1.0 Preliminary, Galaxycore, 2019-07-02
// Document: LCD-DST-3014, 192 pages.
//
// Section 6.1 — Command List (p.91–96)
//   * Regulative Command Set — standard MIPI DCS, p.91–93
//   * Extended Command Set   — GC9A01-specific level-2, p.94
//   * Inter Command Set      — vendor level-3 (gated by INREGEN1/2), p.94–96
// Section 6.2 — Description of Level 1 Command (p.97–151)
// Section 6.3 — Description of Level 2 Command (p.153–163)
// Section 6.4 — Description of Level 3 Command (p.164–180)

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

/// Enter Sleep Mode (Section 6.2.3, p.101) — also called SLPIN.
pub const SLPIN: u8 = 0x10;

/// Sleep Out Mode (Section 6.2.4, p.103). Wait ≥ 120 ms before next command.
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
/// Parameters: SC[15:8] SC[7:0] EC[15:8] EC[7:0] (start/end column, 0..239).
pub const CASET: u8 = 0x2A;

/// Page (Row) Address Set / RASET (Section 6.2.12, p.113).
/// Parameters: SP[15:8] SP[7:0] EP[15:8] EP[7:0] (start/end row, 0..239).
pub const RASET: u8 = 0x2B;

/// Memory Write / RAMWR (Section 6.2.13, p.115). Pixel data follows.
pub const RAMWR: u8 = 0x2C;

/// Write Memory Continue / RAMWRC (Section 6.2.23, p.137). Continues a
/// burst started by [`RAMWR`]; preserves the active CASET/RASET window.
pub const RAMWRC: u8 = 0x3C;

/// Partial Area (Section 6.2.14, p.117).
/// Parameters: SR[15:8] SR[7:0] ER[15:8] ER[7:0].
pub const PTLAR: u8 = 0x30;

/// Vertical Scrolling Definition (Section 6.2.15, p.120).
/// Parameters: TFA, VSA, BFA — top fixed area, scroll area, bottom fixed.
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
/// 2 parameters: STS[8] STS[7:0].
pub const TEARSET: u8 = 0x44;

/// Get Scanline (Section 6.2.25, p.142). Read-only.
pub const GETSCAN: u8 = 0x45;

// ---------------------------------------------------------------------------
// Format / orientation (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Memory Access Control / MADCTL (Section 6.2.18, p.127).
/// Single parameter byte controls scan direction + colour order:
///
/// | Bit | Field | Meaning |
/// |-----|-------|---------|
/// | 7 | MY  | Row address order (0 = top→bottom) |
/// | 6 | MX  | Column address order (0 = left→right) |
/// | 5 | MV  | Row/column exchange (0 = normal) |
/// | 4 | ML  | Vertical refresh order |
/// | 3 | BGR | RGB-BGR order (0 = RGB) |
/// | 2 | MH  | Horizontal refresh order |
/// | 1-0 | — | Don't care |
pub const MADCTL: u8 = 0x36;

/// Convenience MADCTL bit constants (Section 6.2.18, p.127).
pub mod madctl {
    pub const MY: u8 = 0x80;
    pub const MX: u8 = 0x40;
    pub const MV: u8 = 0x20;
    pub const ML: u8 = 0x10;
    pub const BGR: u8 = 0x08;
    pub const MH: u8 = 0x04;
}

/// Pixel Format Set / COLMOD (Section 6.2.22, p.135).
/// Single parameter byte: DPI[6:4] DBI[2:0]. Both fields use the same encoding:
///   0b101 (5) = 16-bit RGB565
///   0b110 (6) = 18-bit RGB666
pub const COLMOD: u8 = 0x3A;

/// COLMOD parameter for 16-bit RGB565 (DPI=5, DBI=5) → 0x55.
pub const COLMOD_RGB565: u8 = 0x55;

/// COLMOD parameter for 18-bit RGB666 (DPI=6, DBI=6) → 0x66 (chip default).
pub const COLMOD_RGB666: u8 = 0x66;

// ---------------------------------------------------------------------------
// Brightness / control (Section 6.2.x — Level 1)
// ---------------------------------------------------------------------------

/// Write Display Brightness / WRDISBV (Section 6.2.26, p.143).
/// Single parameter: DBV[7:0].
pub const WRDISBV: u8 = 0x51;

/// Write CTRL Display / WRCTRLD (Section 6.2.27, p.145).
/// Single parameter: BCTRL DD BL bits.
pub const WRCTRLD: u8 = 0x53;

// ---------------------------------------------------------------------------
// Extended Command Set (Section 6.3 — Level 2 commands, p.153–163)
// ---------------------------------------------------------------------------

/// RGB Interface Signal Control (Section 6.3.1, p.153).
/// 1 parameter: RCM[1:0] VSPL HSPL DPL EPL.
pub const RGBCTRL: u8 = 0xB0;

/// Blanking Porch Control / PORCTRL (Section 6.3.2, p.156).
/// 3 parameters: VFP[3:0], VBP[6:0], HBP[4:0].
pub const PORCTRL: u8 = 0xB5;

/// Display Function Control / DFC (Section 6.3.3, p.158).
/// 3 parameters: 0x00, GS|SS|SM, NL[5:0].
pub const DFC: u8 = 0xB6;

/// Tearing Effect Control (Section 6.3.4, p.161).
/// 1 parameter: te_pol|te_width[6:0].
pub const TECTRL: u8 = 0xBA;

/// Interface Control / IFCTRL (Section 6.3.5, p.163).
/// 2 parameters.
pub const IFCTRL: u8 = 0xF6;

// ---------------------------------------------------------------------------
// Inter Command Set (Section 6.4 — Level 3 commands, p.164–180)
//
// The Level 3 command set is gated: the chip only accepts these commands
// after both [`INREGEN1`] (0xFE) and [`INREGEN2`] (0xEF) have been sent in
// that order. Skip the gate and the writes are silently dropped.
// ---------------------------------------------------------------------------

/// Power Criterion Control / Power Control 7 (Section 6.4.7, p.171, also 6.4.x at p.167).
/// Note: datasheet labels both "Power Control 1 (C1h)" in the TOC and
/// "Power Criterion Control" in the command-list table — same opcode.
/// 1 parameter: vcire bit.
pub const PWCTRL1: u8 = 0xC1;

/// Vcore Voltage Control / Power Control 7 (Section 6.4.7, p.171 — table label A7h).
/// 1 parameter: vdd_ad[3:0].
pub const PWCTRL7: u8 = 0xA7;

/// Vreg1a Voltage Control / Power Control 2 (Section 6.4.4, p.168).
/// 1 parameter: vreg1_vbp_d[6:0]. Default 0x3C.
pub const PWCTRL2: u8 = 0xC3;

/// Vreg1b Voltage Control / Power Control 3 (Section 6.4.5, p.169).
/// 1 parameter: vreg1_vbn_d[6:0]. Default 0x3C.
pub const PWCTRL3: u8 = 0xC4;

/// Vreg2a Voltage Control / Power Control 4 (Section 6.4.6, p.170).
/// 1 parameter: vrh[5:0]. Default 0x28.
pub const PWCTRL4: u8 = 0xC9;

/// Frame Rate (Section 6.4.1, p.164).
/// 3 parameters: DINV[2:0]|RTN1[3:0], RTN2[7:0], (third byte per table).
pub const FRMCTR1: u8 = 0xE8;

/// SPI 2-data control (Section 6.4.2, p.166).
/// 1 parameter: 2data_en|2data_mdt.
pub const SPI2EN: u8 = 0xE9;

/// Charge Pump Frequent Control (table at p.95, cmd 0xEC).
/// 4 parameters covering avdd/avee/vcl/vgh/vgl clock dividers.
pub const CHGPUMP: u8 = 0xEC;

/// Inner (Inter) Register Enable 1 (Section 6.4.8, p.172). No parameters.
/// **Must be sent before any Level 3 / vendor command.** Pair with [`INREGEN2`].
pub const INREGEN1: u8 = 0xFE;

/// Inner (Inter) Register Enable 2 (Section 6.4.9, p.173). No parameters.
/// **Must be sent after [`INREGEN1`] before any Level 3 / vendor command.**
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

/// No Operation. Listed in command-list tables as 00h with no effect.
pub const NOP: u8 = 0x00;
