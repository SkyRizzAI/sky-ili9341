/// ILI9341 command definitions per datasheet.
///
/// Each variant carries its opcode. Parameters are sent separately via the interface.

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum Command {
    Nop = 0x00,
    SoftwareReset = 0x01,
    SleepIn = 0x10,
    SleepOut = 0x11,
    PartialModeOn = 0x12,
    NormalModeOn = 0x13,
    InvertOff = 0x20,
    InvertOn = 0x21,
    GammaSet = 0x26,
    DisplayOff = 0x28,
    DisplayOn = 0x29,
    ColumnAddressSet = 0x2A,
    PageAddressSet = 0x2B,
    MemoryWrite = 0x2C,
    ColorSet = 0x2D,
    MemoryRead = 0x2E,
    PartialArea = 0x30,
    VerticalScrollDefinition = 0x33,
    TearingEffectOff = 0x34,
    TearingEffectOn = 0x35,
    MemoryAccessControl = 0x36,
    VerticalScrollStartAddr = 0x37,
    IdleModeOff = 0x38,
    IdleModeOn = 0x39,
    PixelFormatSet = 0x3A,
    WriteMemoryContinue = 0x3C,
    ReadMemoryContinue = 0x3E,
    SetBrightness = 0x51,
    ContentAdaptiveBrightness = 0x55,
    FrameRateControlNormal = 0xB1,
    FrameRateControlIdle = 0xB2,
    DisplayFunctionControl = 0xB6,
    PowerControl1 = 0xC0,
    PowerControl2 = 0xC1,
    VcomControl1 = 0xC5,
    VcomControl2 = 0xC7,
    PowerControlA = 0xCB,
    PowerControlB = 0xCF,
    PositiveGammaCorrection = 0xE0,
    NegativeGammaCorrection = 0xE1,
    DriverTimingControlA = 0xE8,
    DriverTimingControlB = 0xEA,
    PowerOnSequenceControl = 0xED,
    Enable3Gamma = 0xF2,
    PumpRatioControl = 0xF7,
}

impl Command {
    /// Return the raw opcode byte.
    #[inline]
    pub const fn opcode(self) -> u8 {
        self as u8
    }
}
