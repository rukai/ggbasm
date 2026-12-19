//! Miscellaneous Game Boy hardware constants.

/// The master clock speed of the Game Boy in hertz.
pub const CPU_SPEED_HZ: u32 = 4_194_304;
/// The size of a bank of ROM.
/// ROM is accessed from addresses 0x0000 to 0x3FFF for the fixed bank,
/// and from 0x4000 to 0x7FFF for the switchable bank.
pub const ROM_BANK_SIZE: u32 = 0x4000;
/// The size of a bank of RAM.
/// The video RAM is at 0x8000 to 0x9FFF.
/// The cartridge RAM is at 0xA000 to 0xBFFF.
/// The work RAM is at C000 to DFFF.
pub const RAM_BANK_SIZE: u32 = 0x2000;
/// The width of the Game Boy screen in pixels.
pub const SCREEN_WIDTH: u32 = 160;
/// The height of the Game Boy screen in pixels.
pub const SCREEN_HEIGHT: u32 = 144;
/// The total number of pixels on the Game Boy screen.
pub const SCREEN_PIXELS: u32 = SCREEN_WIDTH * SCREEN_HEIGHT;
