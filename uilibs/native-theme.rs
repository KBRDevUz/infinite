//! Pure Rust native design system. No CSS parser, files, or web runtime.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8);

impl Color {
    pub fn parse(value: &str) -> Result<Self, String> {
        let hex = value.strip_prefix('#').ok_or("expected #RRGGBB")?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected #RRGGBB".into());
        }
        let n = u32::from_str_radix(hex, 16).map_err(|_| "invalid color")?;
        Ok(Self((n >> 16) as u8, (n >> 8) as u8, n as u8))
    }

    pub fn css(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

include!("native-tokens.rs");

/// CSS-equivalent button roles expressed entirely as Rust visual properties.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Danger,
    Chip,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonStyle {
    pub background: Color,
    pub foreground: Color,
    pub border: Color,
    pub radius: i32,
}
impl Palette {
    pub fn load(dark: bool) -> Result<Self, String> {
        Ok(if dark { DARK } else { LIGHT })
    }
    // Badge roles reuse the existing layout variant slots, not button styling.
    pub fn badge(self, variant: Variant) -> ButtonStyle {
        let (background, foreground, border) = match variant {
            Variant::Secondary => (self.raised, self.success, self.success),
            Variant::Danger => (self.raised, self.danger, self.danger),
            Variant::Chip => (self.raised, self.warning, self.warning),
            Variant::Outline => (self.bg, self.text, self.line),
            _ => (self.raised, self.text, self.raised),
        };
        ButtonStyle {
            background,
            foreground,
            border,
            radius: 7,
        }
    }
    pub fn button(self, variant: Variant, pressed: bool) -> ButtonStyle {
        let (background, foreground, border, radius) = match variant {
            Variant::Primary => (
                if pressed {
                    self.accent_strong
                } else {
                    self.accent
                },
                self.on_accent,
                self.accent,
                self.radius,
            ),
            Variant::Secondary => (
                if pressed { self.raised } else { self.surface },
                self.text,
                self.line,
                self.radius,
            ),
            Variant::Outline => (
                if pressed { self.raised } else { self.bg },
                self.text,
                self.line,
                self.radius,
            ),
            Variant::Ghost => (
                if pressed { self.raised } else { self.bg },
                self.text,
                if pressed { self.line } else { self.bg },
                self.radius,
            ),
            Variant::Danger => (
                if pressed { self.raised } else { self.bg },
                self.danger,
                self.danger,
                self.radius,
            ),
            Variant::Chip => (
                if pressed { self.selection } else { self.raised },
                if pressed {
                    self.selection_text
                } else {
                    self.text
                },
                self.line,
                self.radius_pill,
            ),
        };
        ButtonStyle {
            background,
            foreground,
            border,
            radius,
        }
    }
}
