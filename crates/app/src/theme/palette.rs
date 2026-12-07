/// The colors of the interface, as `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub window: u32,
    pub sidebar: u32,
    pub surface: u32,
    pub surface_hover: u32,
    pub surface_active: u32,
    pub border: u32,
    pub accent: u32,
    pub text: u32,
    pub text_muted: u32,
    pub text_faint: u32,
    pub attention: u32,
    pub working: u32,
    pub danger: u32,
    /// Text that can be clicked: the ports of a card.
    pub link: u32,
    pub badge: u32,
    /// Text on `badge` and on `accent`.
    pub on_accent: u32,
    /// Where text is typed.
    pub field: u32,
}

/// The colors a terminal uses where its program set none (PLAN §3G),
/// as `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalColors {
    pub foreground: u32,
    pub background: u32,
    pub cursor: u32,
    pub selection: u32,
    pub ansi: [u32; 16],
}

/// One palette: the interface and the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scheme {
    pub ui: Palette,
    pub terminal: TerminalColors,
}

/// A toggle that is on, as the dictation button while it listens (3F-b):
/// it reads as pressed whether or not the pointer is over it, apart from a
/// button under the pointer, which only gets `surface_active`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pressed {
    pub background: u32,
    pub icon: u32,
    /// A 1 px edge around it, sunk into the bar.
    pub edge: u32,
}

impl Palette {
    pub fn pressed(&self) -> Pressed {
        Pressed {
            background: self.accent,
            icon: self.on_accent,
            edge: self.window,
        }
    }
}
