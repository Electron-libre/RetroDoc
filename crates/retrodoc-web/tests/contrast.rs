//! The contrasts and the sizes of text of the stylesheet, read from its design variables, so that a
//! change of the charter keeps them (WEB-130).

const STYLE: &str = include_str!("../assets/style.css");

/// The value of the design variable `name` in `:root`.
fn variable(name: &str) -> &'static str {
    let root = &STYLE[STYLE.find(":root {").unwrap()..];
    let root = &root[..root.find('}').unwrap()];
    let start = root
        .find(&format!("{name}:"))
        .unwrap_or_else(|| panic!("no {name}"))
        + name.len()
        + 1;
    root[start..start + root[start..].find(';').unwrap()].trim()
}

/// The relative luminance of `#rrggbb` (WCAG 2.1).
fn luminance(hex: &str) -> f64 {
    let channel = |i: usize| {
        let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

fn contrast(a: &str, b: &str) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

// spec: WEB-130
#[test]
fn the_edge_of_a_control_contrasts_three_to_one_with_what_it_sits_on() {
    let edge = variable("--border-control");
    for ground in ["--bg", "--surface", "--surface-2"] {
        let ratio = contrast(edge, variable(ground));
        assert!(ratio >= 3.0, "{edge} on {ground}: {ratio:.2}");
    }
    for control in ["input, select, textarea {", ".chip {"] {
        let rule = &STYLE[STYLE.find(control).unwrap()..];
        let rule = &rule[..rule.find('}').unwrap()];
        assert!(
            rule.contains("border: 1px solid var(--border-control)"),
            "{rule}"
        );
    }
}

/// A size of text in pixels, a root size of 16 px; `None` for a size relative to its parent.
fn pixels(size: &str) -> Option<f64> {
    let size = size.trim();
    if let Some(name) = size.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
        return pixels(variable(name));
    }
    if let Some(rem) = size.strip_suffix("rem") {
        return Some(rem.parse::<f64>().ok()? * 16.0);
    }
    size.strip_suffix("px")?.parse().ok()
}

// spec: WEB-130
#[test]
fn no_text_of_the_stylesheet_is_under_twelve_pixels() {
    let sizes: Vec<&str> = STYLE
        .split("font-size:")
        .skip(1)
        .map(|rest| rest[..rest.find([';', '}']).unwrap()].trim())
        .collect();
    assert!(sizes.len() > 20);
    for size in sizes {
        if let Some(px) = pixels(size) {
            // 0 hides the text of a busy indicator, which shows no text.
            assert!(px == 0.0 || px >= 12.0, "font-size: {size}");
        }
    }
}
