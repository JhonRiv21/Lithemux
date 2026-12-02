//! The palettes of each mode (PLAN §3G).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DarkColors {
    #[default]
    Graphite,
    Midnight,
    Forest,
    Ember,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LightColors {
    #[default]
    Paper,
    Sand,
    Mist,
}

/// The mode and its palette: what the app paints with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Dark(DarkColors),
    Light(LightColors),
}

impl DarkColors {
    pub const ALL: [DarkColors; 4] = [
        DarkColors::Graphite,
        DarkColors::Midnight,
        DarkColors::Forest,
        DarkColors::Ember,
    ];

    /// As stored in the settings.
    pub fn as_str(self) -> &'static str {
        match self {
            DarkColors::Graphite => "graphite",
            DarkColors::Midnight => "midnight",
            DarkColors::Forest => "forest",
            DarkColors::Ember => "ember",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|colors| colors.as_str() == name)
    }
}

impl LightColors {
    pub const ALL: [LightColors; 3] = [LightColors::Paper, LightColors::Sand, LightColors::Mist];

    /// As stored in the settings.
    pub fn as_str(self) -> &'static str {
        match self {
            LightColors::Paper => "paper",
            LightColors::Sand => "sand",
            LightColors::Mist => "mist",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|colors| colors.as_str() == name)
    }
}
