use crate::storage::Look;

type Choice = (&'static str, &'static str);

pub struct LookOption {
    pub name: &'static str,
    pub icon: &'static str,
    pub hint: &'static str,
    pub choices: &'static [Choice],
    pub is_color: bool,
    read: fn(&str) -> Option<String>,
    get: fn(&Look) -> String,
    set: fn(&mut Look, &str),
}

struct Palette {
    name: &'static str,
    colors: [&'static str; 5],
}

const PALETTES: [Palette; 6] = [
    Palette { name: "Dark", colors: ["#19191b", "#f2f2f2", "#4c9dff", "#ffffff1a", "#ffffff1f"] },
    Palette { name: "Light", colors: ["#fafafa", "#1d1d1f", "#1a73e8", "#00000014", "#00000022"] },
    Palette { name: "Midnight", colors: ["#0d1b33", "#e6edf7", "#5ac8f5", "#5ac8f526", "#5ac8f533"] },
    Palette { name: "Forest", colors: ["#13221a", "#e8f3ec", "#3fd968", "#3fd96824", "#3fd96833"] },
    Palette { name: "Plum", colors: ["#241529", "#f6eaf9", "#d98cff", "#d98cff24", "#d98cff33"] },
    Palette { name: "Sand", colors: ["#f5ecdc", "#3b3024", "#b8621b", "#3b30241a", "#3b30242b"] },
];

const COLOR_HINT: &str = "Pick a color or type one like #19191b";

pub const OPTIONS: [LookOption; 13] = [
    LookOption {
        name: "Theme",
        icon: "palette",
        hint: "Pick a set of colors",
        choices: &[
            ("Dark", "Dark"),
            ("Light", "Light"),
            ("Midnight", "Midnight"),
            ("Forest", "Forest"),
            ("Plum", "Plum"),
            ("Sand", "Sand"),
        ],
        is_color: false,
        read: |_| None,
        get: |look| palette_of(look).to_string(),
        set: use_palette,
    },
    LookOption {
        name: "Background color",
        icon: "paint-bucket",
        hint: COLOR_HINT,
        choices: &[
            ("Black", "#000000"),
            ("Graphite", "#19191b"),
            ("Slate", "#1f2933"),
            ("Navy", "#0d1b33"),
            ("Pine", "#13221a"),
            ("Aubergine", "#241529"),
            ("Sand", "#f5ecdc"),
            ("White", "#ffffff"),
        ],
        is_color: true,
        read: solid_color,
        get: |look| look.background.clone(),
        set: |look, value| look.background = value.to_string(),
    },
    LookOption {
        name: "Transparency",
        icon: "blend",
        hint: "Pick how see-through it is or type 0 to 90",
        choices: &[("None", "0"), ("5%", "5"), ("10%", "10"), ("20%", "20"), ("30%", "30"), ("50%", "50")],
        is_color: false,
        read: |text| number(text, 0., 90.),
        get: |look| short(((1. - look.opacity) * 100.).round()),
        set: |look, value| look.opacity = (100. - amount(value)).round() / 100.,
    },
    LookOption {
        name: "Text color",
        icon: "type",
        hint: COLOR_HINT,
        choices: &[
            ("White", "#ffffff"),
            ("Light gray", "#f2f2f2"),
            ("Cream", "#f7efdf"),
            ("Ice", "#e6edf7"),
            ("Dark gray", "#1d1d1f"),
            ("Black", "#000000"),
        ],
        is_color: true,
        read: solid_color,
        get: |look| look.text.clone(),
        set: |look, value| look.text = value.to_string(),
    },
    LookOption {
        name: "Accent color",
        icon: "droplet",
        hint: COLOR_HINT,
        choices: &[
            ("Blue", "#4c9dff"),
            ("Cyan", "#5ac8f5"),
            ("Green", "#3fd968"),
            ("Yellow", "#ffd60a"),
            ("Orange", "#ff9f3a"),
            ("Red", "#ff5a50"),
            ("Pink", "#ff5c8a"),
            ("Purple", "#c77dff"),
        ],
        is_color: true,
        read: any_color,
        get: |look| look.accent.clone(),
        set: |look, value| look.accent = value.to_string(),
    },
    LookOption {
        name: "Selection color",
        icon: "highlighter",
        hint: "Pick a color or type one like #4c9dff40",
        choices: &[
            ("Light", "#ffffff1a"),
            ("Dark", "#00000014"),
            ("Blue", "#4c9dff40"),
            ("Green", "#3fd96840"),
            ("Orange", "#ff9f3a40"),
            ("Pink", "#ff5c8a40"),
            ("Purple", "#c77dff40"),
        ],
        is_color: true,
        read: any_color,
        get: |look| look.selection.clone(),
        set: |look, value| look.selection = value.to_string(),
    },
    LookOption {
        name: "Border color",
        icon: "square-dashed",
        hint: COLOR_HINT,
        choices: &[
            ("Light", "#ffffff1f"),
            ("Dark", "#00000022"),
            ("White", "#ffffff"),
            ("Blue", "#4c9dff"),
            ("Green", "#3fd968"),
            ("Orange", "#ff9f3a"),
            ("Pink", "#ff5c8a"),
            ("Purple", "#c77dff"),
        ],
        is_color: true,
        read: any_color,
        get: |look| look.border.clone(),
        set: |look, value| look.border = value.to_string(),
    },
    LookOption {
        name: "Border width",
        icon: "square",
        hint: "Pick a width or type 0 to 10",
        choices: &[("None", "0"), ("Thin", "1"), ("Medium", "2"), ("Thick", "4")],
        is_color: false,
        read: |text| number(text, 0., 10.),
        get: |look| short(look.border_width),
        set: |look, value| look.border_width = amount(value),
    },
    LookOption {
        name: "Corners",
        icon: "square-round-corner",
        hint: "Pick a roundness or type 0 to 60",
        choices: &[
            ("Square", "0"),
            ("Slightly round", "8"),
            ("Round", "16"),
            ("Very round", "26"),
            ("Extremely round", "45"),
        ],
        is_color: false,
        read: |text| number(text, 0., 60.),
        get: |look| short(look.corner_radius),
        set: |look, value| look.corner_radius = amount(value),
    },
    LookOption {
        name: "Window size",
        icon: "scaling",
        hint: "Pick a size or type one like 800 x 500",
        choices: &[
            ("Small", "600 x 400"),
            ("Normal", "750 x 475"),
            ("Large", "900 x 600"),
            ("Very large", "1100 x 750"),
        ],
        is_color: false,
        read: size,
        get: |look| format!("{} x {}", short(look.width), short(look.height)),
        set: |look, value| {
            if let Some((width, height)) = value.split_once(" x ") {
                (look.width, look.height) = (amount(width), amount(height));
            }
        },
    },
    LookOption {
        name: "Position",
        icon: "move",
        hint: "Pick where WinCast opens",
        choices: &[
            ("Center", "center"),
            ("Top", "top"),
            ("Bottom", "bottom"),
            ("Left", "left"),
            ("Right", "right"),
            ("Top left", "top left"),
            ("Top right", "top right"),
            ("Bottom left", "bottom left"),
            ("Bottom right", "bottom right"),
        ],
        is_color: false,
        read: |_| None,
        get: |look| look.position.to_lowercase(),
        set: |look, value| look.position = value.to_string(),
    },
    LookOption {
        name: "Distance to the edge",
        icon: "ruler",
        hint: "Pick a distance or type 0 to 500",
        choices: &[("None", "0"), ("Small", "20"), ("Normal", "60"), ("Large", "150")],
        is_color: false,
        read: |text| number(text, 0., 500.),
        get: |look| short(look.margin),
        set: |look, value| look.margin = amount(value),
    },
    LookOption {
        name: "Results",
        icon: "arrow-up-down",
        hint: "Pick where the results are",
        choices: &[("Below the search", "below"), ("Above the search", "above")],
        is_color: false,
        read: |_| None,
        get: |look| look.results.to_lowercase(),
        set: |look, value| look.results = value.to_string(),
    },
];

impl LookOption {
    pub fn value(&self, look: &Look) -> String {
        (self.get)(look)
    }

    pub fn label(&self, look: &Look) -> String {
        let value = self.value(look);
        let known = self.choices.iter().find(|choice| choice.1 == value);
        known.map_or(value, |choice| choice.0.to_string())
    }

    pub fn typed(&self, text: &str) -> Option<String> {
        (self.read)(text.trim()).filter(|value| self.choices.iter().all(|choice| choice.1 != value))
    }

    pub fn next(&self, look: &Look, is_forward: bool) -> &'static str {
        let (value, count) = (self.value(look), self.choices.len());
        let at = self.choices.iter().position(|choice| choice.1 == value);
        let next = match (at, is_forward) {
            (Some(at), true) => (at + 1) % count,
            (Some(at), false) => (at + count - 1) % count,
            (None, _) => 0,
        };
        self.choices[next].1
    }

    pub fn change(&self, look: &mut Look, value: &str) {
        (self.set)(look, value);
    }
}

pub fn palette_colors(name: &str) -> Option<[&'static str; 5]> {
    PALETTES.iter().find(|palette| palette.name == name).map(|palette| palette.colors)
}

fn colors_of(look: &mut Look) -> [&mut String; 5] {
    [&mut look.background, &mut look.text, &mut look.accent, &mut look.selection, &mut look.border]
}

fn palette_of(look: &Look) -> &'static str {
    let mut look = look.clone();
    let colors = colors_of(&mut look);
    let same = |palette: &&Palette| palette.colors.iter().zip(&colors).all(|(a, b)| a.eq_ignore_ascii_case(b));
    PALETTES.iter().find(same).map_or("Custom", |palette| palette.name)
}

fn use_palette(look: &mut Look, name: &str) {
    if let Some(palette) = PALETTES.iter().find(|palette| palette.name == name) {
        colors_of(look).into_iter().zip(palette.colors).for_each(|(old, new)| *old = new.to_string());
    }
}

fn any_color(text: &str) -> Option<String> {
    let digits = text.trim_start_matches('#').to_lowercase();
    let is_color = matches!(digits.len(), 6 | 8) && digits.chars().all(|digit| digit.is_ascii_hexdigit());
    is_color.then(|| format!("#{digits}"))
}

fn solid_color(text: &str) -> Option<String> {
    any_color(text).filter(|color| color.len() == 7)
}

fn number(text: &str, lowest: f32, highest: f32) -> Option<String> {
    let value: f32 = text.trim_end_matches(['%', 'p', 'x']).trim().parse().ok()?;
    (lowest..=highest).contains(&value).then(|| short(value.round()))
}

fn size(text: &str) -> Option<String> {
    let (width, height) = text.split_once(['x', 'X', '*'])?;
    Some(format!("{} x {}", number(width, 500., 1600.)?, number(height, 300., 1200.)?))
}

fn amount(value: &str) -> f32 {
    value.parse().unwrap_or_default()
}

fn short(value: f32) -> String {
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::{LookOption, OPTIONS};
    use crate::storage::Look;

    fn option(name: &str) -> &'static LookOption {
        OPTIONS.iter().find(|option| option.name == name).unwrap()
    }

    #[test]
    fn every_choice_can_be_read_back() {
        for option in &OPTIONS {
            for (label, value) in option.choices {
                let mut look = Look::default();
                option.change(&mut look, value);
                assert_eq!((option.value(&look).as_str(), option.label(&look).as_str()), (*value, *label));
            }
        }
    }

    #[test]
    fn goes_around_the_choices() {
        let (corners, mut look) = (option("Corners"), Look::default());
        assert_eq!([corners.next(&look, true), corners.next(&look, false)], ["45", "16"]);
        look.corner_radius = 45.;
        assert_eq!(corners.next(&look, true), "0");
        look.corner_radius = 33.;
        assert_eq!(corners.next(&look, true), "0");
    }

    #[test]
    fn names_the_default_look() {
        let label = |name: &str| option(name).label(&Look::default());
        assert_eq!([label("Theme"), label("Corners"), label("Window size")], ["Dark", "Very round", "Normal"]);
        assert_eq!([label("Transparency"), label("Position")], ["5%", "Center"]);
    }

    #[test]
    fn takes_typed_values() {
        assert_eq!(option("Accent color").typed("ABCDEF").as_deref(), Some("#abcdef"));
        assert_eq!(option("Transparency").typed("37%").as_deref(), Some("37"));
        assert_eq!(option("Window size").typed("800x500").as_deref(), Some("800 x 500"));
    }

    #[test]
    fn refuses_wrong_values() {
        assert_eq!(option("Accent color").typed("red"), None);
        assert_eq!(option("Background color").typed("#19191b80"), None);
        assert_eq!(option("Transparency").typed("95"), None);
        assert_eq!(option("Window size").typed("10x10"), None);
    }

    #[test]
    fn notices_custom_colors() {
        let look = Look { accent: "#123456".into(), ..Look::default() };
        assert_eq!(option("Theme").label(&look), "Custom");
    }
}
