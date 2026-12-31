//! The native palette reads the same checked-in CSS custom properties as web.
pub const CSS: &str = include_str!("infinite.css");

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub raised: Color,
    pub text: Color,
    pub muted: Color,
    pub line: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub focus: Color,
    pub danger: Color,
    pub gap: i32,
    pub padding: i32,
    pub radius: i32,
}

impl Palette {
    pub fn load(dark: bool) -> Result<Self, String> {
        let block = |selector: &str| {
            CSS.split_once(selector)
                .and_then(|(_, tail)| tail.split_once('}'))
                .map(|(body, _)| body)
                .ok_or_else(|| format!("missing CSS theme {selector}"))
        };
        let light = block(":root {")?;
        let colors = if dark {
            block(":root[data-theme=\"dark\"] {")?
        } else {
            light
        };
        let property = |body: &str, name: &str| {
            body.lines()
                .find_map(|line| {
                    let (key, value) = line.trim().split_once(':')?;
                    (key == name).then(|| value.trim().trim_end_matches(';').to_owned())
                })
                .ok_or_else(|| format!("missing CSS token {name}"))
        };
        let color = |name| Color::parse(&property(colors, name)?);
        let px = |name| -> Result<i32, String> {
            property(light, name)?
                .strip_suffix("px")
                .ok_or("invalid CSS length")?
                .parse::<i32>()
                .map_err(|_| "invalid CSS length".into())
        };
        Ok(Self {
            bg: color("--ui-bg")?,
            surface: color("--ui-surface")?,
            raised: color("--ui-raised")?,
            text: color("--ui-text")?,
            muted: color("--ui-muted")?,
            line: color("--ui-line")?,
            accent: color("--ui-accent")?,
            on_accent: color("--ui-on-accent")?,
            focus: color("--ui-focus")?,
            danger: color("--ui-danger")?,
            gap: px("--ui-space-2")?,
            padding: px("--ui-space-3")?,
            radius: px("--ui-radius-sm")?,
        })
    }
}
