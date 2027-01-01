//! The palette may be changed by anyone: this says when a change makes something hard to read.

use std::collections::BTreeSet;

use aymur::palette::BUILT_IN;
use serde_json::Value;

fn light(hex: &str) -> f64 {
    let channel = |i: usize| {
        let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).expect("a color is #RRGGBB")) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

fn contrast(a: &str, b: &str) -> f64 {
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn both_themes_can_be_read() {
    const TEXT: [(&str, &[&str]); 5] = [
        ("foreground", &["background", "accent", "card", "pending", "danger"]),
        ("popover-foreground", &["popover"]),
        ("muted-foreground", &["background", "accent", "popover", "pending"]),
        ("primary", &["background", "accent", "popover", "pending"]),
        ("primary-foreground", &["primary"]),
    ];
    const LINES: [(&str, &[&str]); 4] = [
        ("danger-line", &["danger", "background"]),
        ("line", &["background"]),
        ("input", &["card"]),
        ("ring", &["background"]),
    ];
    let json: Value = serde_json::from_str(BUILT_IN).unwrap();
    let themes = [&json["cssVars"]["light"], &json["cssVars"]["dark"]];
    let mut wrong = vec![];
    for colors in themes {
        for (pairs, least) in [(&TEXT[..], 4.5), (&LINES[..], 3.0)] {
            for (ink, on) in pairs
                .iter()
                .flat_map(|(ink, under)| under.iter().map(move |on| (ink, on)))
            {
                let found = contrast(colors[ink].as_str().unwrap(), colors[on].as_str().unwrap());
                if found < least {
                    wrong.push(format!("{ink} on {on} ({}) is {found:.2}, wants {least}", colors[on]));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let names = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<BTreeSet<_>>();
    assert_eq!(
        names(themes[0]),
        names(themes[1]),
        "a color is missing in one of the themes"
    );
}
