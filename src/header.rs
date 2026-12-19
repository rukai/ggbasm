//! Define the ROM header via a typed interface.
//!
//! The Header struct is the main type, create one with the values needed for your rom.
//! Then pass it the RomBuilder via add_header.

/// A value that represents whether a game needs the features of a Game Boy Color.
pub enum ColorSupport {
    /// This is an original black-and-white Game Boy game.
    Unsupported,
    /// This is a Game Boy Color game that can be played on an original Game Boy.
    SupportedBackwardsCompatible,
    /// This game can only be played on a Game Boy Color.
    SupportedNotBackwardsCompatible,
}

impl ColorSupport {
    /// Translate this value into the appropriate byte for address 0x0143 in the ROM header.
    pub fn byte(&self) -> u8 {
        match self {
            ColorSupport::Unsupported => 0x00,
            ColorSupport::SupportedBackwardsCompatible => 0x80,
            ColorSupport::SupportedNotBackwardsCompatible => 0xC0,
        }
    }

    /// True if this game may use the features of the Game Boy Color.
    pub fn is_supported(&self) -> bool {
        match self {
            ColorSupport::Unsupported => false,
            ColorSupport::SupportedBackwardsCompatible => true,
            ColorSupport::SupportedNotBackwardsCompatible => true,
        }
    }
}

/// The game's cartridge hardware, as stored in byte 0x0147 of the header in the ROM.
pub enum CartridgeType {
    /// No mapper chip limits a game to 32 KiB of ROM.
    RomOnly,
    /// The MBC1 mapper chip supports upto 2 MiB of ROM.
    Mbc1,
    /// The MBC1 mapper chip supports upto 2 MiB of ROM, plus up to 32 KiB of RAM.
    Mbc1Ram,
    /// The MBC1 mapper chip supports upto 2 MiB of ROM, plus up to 32 KiB of RAM, plus a battery for saving data.
    Mbc1RamBattery,
    /// The MBC2 mapper chip supports upto 256 KiB of ROM and includes 512 half-byte nibbles of RAM within the chip.
    Mbc2,
    /// The MBC2 mapper chip supports upto 256 KiB of ROM and includes 512 half-byte nibbles of RAM within the chip,
    /// plus a battery to save the content of the RAM.
    Mbc2Battery,
    /// The meaning of this type is unknown.
    RomRam,
    /// The meaning of this type is unknown.
    RomRamBattery,
    /// The MMM01 mapper chip is used for multi-game cartridges. It simulates an MBC1 for each game contained in the
    /// cartridge.
    Mmm01,
    /// The MMM01 mapper chip is used for multi-game cartridges. It simulates an MBC1 for each game contained in the
    /// cartridge.
    Mmm01Ram,
    /// The MMM01 mapper chip is used for multi-game cartridges. It simulates an MBC1 for each game contained in the
    /// cartridge.
    Mmm01RamBattery,
    /// The MBC3 mapper chip contains a real-time clock that may continue to run even when the Game Boy is off,
    /// using the cartridge's battery.
    Mbc3TimerBattery,
    /// The MBC3 mapper chip contains a real-time clock that may continue to run even when the Game Boy is off,
    /// using the cartridge's battery.
    Mbc3TimerRamBattery,
    /// The MBC3 mapper chip without its real-time clock.
    Mbc3,
    /// The MBC3 mapper chip without its real-time clock.
    Mbc3Ram,
    /// The MBC3 mapper chip without its real-time clock.
    Mbc3RamBattery,
    /// The MBC5 mapper chip supported the Double Speed Mode of the Game Boy Color.
    Mbc5,
    /// The MBC5 mapper chip supported the Double Speed Mode of the Game Boy Color.
    Mbc5Ram,
    /// The MBC5 mapper chip supported the Double Speed Mode of the Game Boy Color.
    Mbc5RamBattery,
    /// The MBC5 mapper chip, plus a rumble motor built into the cartridge.
    Mbc5Rumble,
    /// The MBC5 mapper chip, plus a rumble motor built into the cartridge.
    Mbc5RumbleRam,
    /// The MBC5 mapper chip, plus a rumble motor built into the cartridge.
    Mbc5RumbleRamBattery,
    /// The Pocket Camera is a digital camera accessory for the Game Boy.
    PocketCamera,
    /// The HuC3 is a mapper chip created by Hudson Soft that includes a real-time clock,
    /// a speaker, infrared communicator, and replaceable battery.
    HuC3,
    /// The HuC1 is a mapper chip created by Hudson Soft that includes infrared communication.
    HuC1RamBattery,
    /// Any value for the 0x0147 byte in the game's header.
    Unknown(u8),
}

impl CartridgeType {
    /// Translate this value into the appropriate byte for address 0x0147 in the ROM header.
    pub fn byte(&self) -> u8 {
        match self {
            CartridgeType::RomOnly => 0x00,
            CartridgeType::Mbc1 => 0x01,
            CartridgeType::Mbc1Ram => 0x02,
            CartridgeType::Mbc1RamBattery => 0x03,
            CartridgeType::Mbc2 => 0x05,
            CartridgeType::Mbc2Battery => 0x06,
            CartridgeType::RomRam => 0x08,
            CartridgeType::RomRamBattery => 0x09,
            CartridgeType::Mmm01 => 0x0B,
            CartridgeType::Mmm01Ram => 0x0C,
            CartridgeType::Mmm01RamBattery => 0x0D,
            CartridgeType::Mbc3TimerBattery => 0x0F,
            CartridgeType::Mbc3TimerRamBattery => 0x10,
            CartridgeType::Mbc3 => 0x11,
            CartridgeType::Mbc3Ram => 0x12,
            CartridgeType::Mbc3RamBattery => 0x13,
            CartridgeType::Mbc5 => 0x19,
            CartridgeType::Mbc5Ram => 0x1A,
            CartridgeType::Mbc5RamBattery => 0x1B,
            CartridgeType::Mbc5Rumble => 0x1C,
            CartridgeType::Mbc5RumbleRam => 0x1D,
            CartridgeType::Mbc5RumbleRamBattery => 0x1E,
            CartridgeType::PocketCamera => 0xFC,
            CartridgeType::HuC3 => 0xFE,
            CartridgeType::HuC1RamBattery => 0xFF,
            CartridgeType::Unknown(value) => *value,
        }
    }

    /// Translate the header byte value.
    pub fn variant(value: u8) -> CartridgeType {
        match value {
            0x00 => CartridgeType::RomOnly,
            0x01 => CartridgeType::Mbc1,
            0x02 => CartridgeType::Mbc1Ram,
            0x03 => CartridgeType::Mbc1RamBattery,
            0x05 => CartridgeType::Mbc2,
            0x06 => CartridgeType::Mbc2Battery,
            0x08 => CartridgeType::RomRam,
            0x09 => CartridgeType::RomRamBattery,
            0x0B => CartridgeType::Mmm01,
            0x0C => CartridgeType::Mmm01Ram,
            0x0D => CartridgeType::Mmm01RamBattery,
            0x0F => CartridgeType::Mbc3TimerBattery,
            0x10 => CartridgeType::Mbc3TimerRamBattery,
            0x11 => CartridgeType::Mbc3,
            0x12 => CartridgeType::Mbc3Ram,
            0x13 => CartridgeType::Mbc3RamBattery,
            0x19 => CartridgeType::Mbc5,
            0x1A => CartridgeType::Mbc5Ram,
            0x1B => CartridgeType::Mbc5RamBattery,
            0x1C => CartridgeType::Mbc5Rumble,
            0x1D => CartridgeType::Mbc5RumbleRam,
            0x1E => CartridgeType::Mbc5RumbleRamBattery,
            0xFC => CartridgeType::PocketCamera,
            0xFE => CartridgeType::HuC3,
            0xFF => CartridgeType::HuC1RamBattery,
            a => CartridgeType::Unknown(a),
        }
    }
}

/// The amount of RAM contained in the game's cartridge.
pub enum RamType {
    /// This game uses only the Game Boy's internal RAM.
    None,
    /// This game uses RAM provided by the MBC2 mapper chip.
    /// In the game's header, this is the same as no RAM.
    Mbc2,
    /// The cartridge includes 2 KiB of RAM.
    Some2KB,
    /// The cartridge includes 8 KiB of RAM in 1 bank.
    Some8KB,
    /// The cartridge includes 32 KiB of RAM in 4 banks of 8 KiB each.
    Some32KB,
}

impl RamType {
    /// Translate this value into the appropriate byte for address 0x0149 in the ROM header.
    pub fn byte(&self) -> u8 {
        match self {
            RamType::None => 0,
            RamType::Mbc2 => 0,
            RamType::Some2KB => 1,
            RamType::Some8KB => 2,
            RamType::Some32KB => 3,
        }
    }
}

/// The header in the ROM of every Game Boy game from 0x0104 to 0x014F.
///
/// It does not include the entry point instructions that are stored from 0x0100 to 0x0103.
///
/// It does not include the ROM size which is stored at 0x0148, because that is automatically
/// calculated when the ROM is generated based on its size.
pub struct Header {
    /// The 11-byte title of the game in uppercase ASCII, from 0x0134 to 0x013E.
    /// If this string is shorter than 11 bytes, it will be padded with zeros when the header
    /// is written.
    /// The next four bytes are the manufacturer code, from 0x013F to 0x0142, which may
    /// be included by making this string 15 bytes long.
    pub title: String,
    /// The byte at 0x0143 indicates whether the game requires a Color Game Boy.
    pub color_support: ColorSupport,
    /// A 2-byte ASCII code that represents the game's publisher, known as the licensee.
    /// If it is less than 2 bytes, the following bytes will be padded with zeros when the header
    /// is written. For example, Nintendo is "31", LJN is "56", and Konami is "A4".
    ///
    /// The old license byte is automatically set to 0x33 when writing the header. The old license is
    /// obsolete and 0x33 is required by newer hardware.
    pub licence: String,
    /// This determines whether the Super Game Boy is supported.
    /// If it is true, then the byte at 0x0146 is set to 0x03.
    /// The Super Game Boy will ignore any command coming from a game that does not have this set.
    pub sgb_support: bool,
    /// The byte at 0x0147 represents the kind of hardware that stores the game, including the mapper.
    pub cartridge_type: CartridgeType,
    /// The byte at 0x0149 represents the amount of RAM in this game's cartridge, in addition to
    /// the Game Boy's internal ram.
    pub ram_type: RamType,
    /// True if this game is intended for the Japanese market. This is stored at 0x014A as a 0x01.
    pub japanese: bool,
    /// A one-byte version number of the game. Its value does not matter and it usually zero.
    pub version_number: u8,
}

impl Header {
    /// Write the header into the given ROM, starting at 0x0104.
    /// The `rom` should already contain 0x0103 bytes, so that this method will start writing
    /// with the byte at 0x0104. This method may panic if `rom` is not in the correct state.
    ///
    /// The `rom_size_factor` specifies how much ROM is on the cartridge. The amount of ROM
    /// is determined by this formula: `32 KiB * (1 << rom_size_factor)`.
    /// In other words, a value of 0 means 32 KiB of ROM, and each higher value means twice
    /// as much ROM.
    /// This byte is stored at 0x0148.
    pub fn write(&self, rom: &mut Vec<u8>, rom_size_factor: u8) {
        rom.extend(LOGO.iter());
        let title = self.title.as_bytes();
        rom.extend(title);
        if title.len() < 0x10 {
            for _ in 0..0xF - title.len() {
                rom.push(0x00);
            }
            rom.push(self.color_support.byte());
        }

        rom.extend(self.licence.as_bytes());
        for _ in 0..0x2 - self.licence.as_bytes().len() {
            rom.push(0x00);
        }
        rom.push(if self.sgb_support { 0x03 } else { 0x00 });
        rom.push(self.cartridge_type.byte());
        rom.push(rom_size_factor);
        rom.push(self.ram_type.byte());
        rom.push(if self.japanese { 0x00 } else { 0x01 });
        rom.push(0x33); // we are using the new license, so set old license accordingly
        rom.push(self.version_number);

        let mut checksum: u8 = 0;
        for byte in &rom[0x0134..0x014D] {
            checksum = checksum.wrapping_sub(*byte);
            checksum = checksum.wrapping_sub(1);
        }
        rom.push(checksum);

        // Global checksum, gameboy doesnt care about these
        rom.push(0x00);
        rom.push(0x00);
    }
}

/// The bitmap image that is automatically displayed when the Game Boy starts.
/// The Game Boy will not start unless the image exactly matches these bytes,
/// so these bytes are required to be in the ROM from address 0x0104 to 0x0133.
static LOGO: [u8; 0x30] = [
    0xCE, 0xED, 0x66, 0x66, 0xCC, 0x0D, 0x00, 0x0B, 0x03, 0x73, 0x00, 0x83, 0x00, 0x0C, 0x00, 0x0D,
    0x00, 0x08, 0x11, 0x1F, 0x88, 0x89, 0x00, 0x0E, 0xDC, 0xCC, 0x6E, 0xE6, 0xDD, 0xDD, 0xD9, 0x99,
    0xBB, 0xBB, 0x67, 0x63, 0x6E, 0x0E, 0xEC, 0xCC, 0xDD, 0xDC, 0x99, 0x9F, 0xBB, 0xB9, 0x33, 0x3E,
];
