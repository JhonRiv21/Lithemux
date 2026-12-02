//! The 16 ANSI colors of the terminals, as `0xRRGGBB` (PLAN §3G): each
//! palette has its own set, and these are the sets they share.

/// The dark palettes.
pub const DARK_ANSI: [u32; 16] = [
    0x1d1f21, 0xcc6666, 0xb5bd68, 0xf0c674, 0x81a2be, 0xb294bb, 0x8abeb7, 0xc5c8c6, 0x666666,
    0xd54e53, 0xb9ca4a, 0xe7c547, 0x7aa6da, 0xc397d8, 0x70c0b1, 0xeaeaea,
];

/// Paper's, as it was: on a white background the «white» entries are grays,
/// so that text a program paints with them can still be read.
pub const LIGHT_ANSI: [u32; 16] = [
    0x1d1f21, 0xc82829, 0x5a7a00, 0x9a7600, 0x2f66c8, 0x8959a8, 0x2a8086, 0x6e706c, 0x666666,
    0xc82829, 0x5a7a00, 0x9a7600, 0x2f66c8, 0x8959a8, 0x2a8086, 0x4d4d4c,
];

/// The new light palettes: Paper's, with yellow and cyan darker so that
/// every color reaches 4.5:1 on their backgrounds.
pub const CLEAR_LIGHT_ANSI: [u32; 16] = [
    0x1d1f21, 0xc82829, 0x5a7a00, 0x7f6200, 0x2f66c8, 0x8959a8, 0x237479, 0x6e706c, 0x666666,
    0xc82829, 0x5a7a00, 0x7f6200, 0x2f66c8, 0x8959a8, 0x237479, 0x4d4d4c,
];
