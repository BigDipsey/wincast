const BLACK: u32 = 0x000000ff;
pub const WHITE: u32 = 0xffffffff;
pub const SOLID: u32 = 0xff;
const STEPS: u8 = 10;
const TEXT_CONTRAST: f32 = 4.5;
const NEW_TEXT_CONTRAST: f32 = 10.;

pub fn read_color(text: &str) -> Option<u32> {
    let digits = text.trim().trim_start_matches('#');
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        6 => Some(value << 8 | SOLID),
        8 => Some(value),
        _ => None,
    }
}

pub fn readable_text(text: u32, background: u32) -> u32 {
    if contrast(text, background) >= TEXT_CONTRAST { text } else { readable(text, background, NEW_TEXT_CONTRAST) }
}

pub fn readable(color: u32, background: u32, least: f32) -> u32 {
    if contrast(color, background) >= least {
        return color;
    }
    let end = if contrast(BLACK, background) > contrast(WHITE, background) { BLACK } else { WHITE };
    let steps = (1..STEPS).map(|step| mix(color, end, f32::from(step) / f32::from(STEPS)));
    steps.into_iter().find(|color| contrast(*color, background) >= least).unwrap_or(end)
}

pub fn over(color: u32, background: u32) -> u32 {
    mix(background, color, (color & SOLID) as f32 / SOLID as f32)
}

pub fn contrast(a: u32, b: u32) -> f32 {
    let (a, b) = (brightness(a), brightness(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn brightness(color: u32) -> f32 {
    let parts = color.to_be_bytes().map(|part| (f32::from(part) / 255.).powf(2.2));
    parts[0] * 0.2126 + parts[1] * 0.7152 + parts[2] * 0.0722
}

pub fn mix(from: u32, to: u32, part: f32) -> u32 {
    let (from, to) = (from.to_be_bytes(), to.to_be_bytes());
    let mixed = |at: usize| (f32::from(from[at]) + (f32::from(to[at]) - f32::from(from[at])) * part).round() as u8;
    u32::from_be_bytes([mixed(0), mixed(1), mixed(2), 0xff])
}
