use super::*;
use crate::oklch::delta_e;
use crate::scheme::{Look, Options};
use crate::testing::catalog::tests::{golden_dir, references};
use crate::testing::{self, Choice};

/// The window of `examples/themes.rs`, whole.
#[allow(dead_code, reason = "the example is a program")]
#[path = "../../examples/themes.rs"]
mod home;

/// The words of a settings page and of a file of settings: each theme has its own.
#[test]
fn every_theme_is_listed_once() {
    for (at, theme) in Theme::ALL.iter().enumerate() {
        assert_eq!(theme.to_string(), theme.name());
        for other in &Theme::ALL[at + 1..] {
            assert_ne!(theme.name(), other.name());
        }
    }
    // The light ones come first.
    let light = Theme::ALL.map(|theme| Look::build(theme.palette(), Options::default()).light);
    assert!(light.is_sorted_by(|one, next| one >= next), "{light:?}");
}

/// A glance tells one theme from another: by its panels and its window together, or by its accent.
#[test]
fn no_two_themes_look_alike() {
    let signs = |theme: Theme| {
        let palette = theme.palette();
        [
            palette.materials.base,
            palette.tokens.panel,
            palette.tokens.accent,
        ]
    };
    for (at, theme) in Theme::ALL.into_iter().enumerate() {
        for other in Theme::ALL.into_iter().skip(at + 1) {
            let [base, panel, accent] =
                std::array::from_fn(|which| delta_e(signs(theme)[which], signs(other)[which]));
            let apart: f32 = base + panel + accent;
            assert!(apart > 0.12, "{theme} and {other}: {apart:.3} apart");
            assert!(
                accent > 0.08,
                "{theme} and {other}: accents {accent:.3} apart"
            );
        }
    }
}

/// On, all is well, attention, danger: four colours in every theme.
#[test]
fn the_meanings_of_a_theme_are_apart() {
    let mut near = Vec::new();
    for theme in Theme::ALL {
        let look = Look::build(theme.palette(), Options::default());
        let t = &look.colors;
        let signs = [
            ("accent", t.accent),
            ("live", t.live),
            ("warning", t.warning),
            ("danger", t.danger),
        ];
        for (at, (one, color)) in signs.into_iter().enumerate() {
            for (other, against) in signs.into_iter().skip(at + 1) {
                let apart = delta_e(color, against);
                if apart < 0.1 {
                    near.push(format!("{theme}: {one} and {other}, {apart:.3}"));
                }
            }
        }
    }
    assert!(near.is_empty(), "{near:#?}");
}

/// A window in every ready theme against `golden/theme-<name>.png`: the parts beside each other, in the
/// colours of a theme that no sheet of a part is drawn in.
#[test]
fn a_window_in_every_theme_matches_its_sheet() {
    if !golden_dir().is_dir() {
        return;
    }
    let references = references();
    let mut failures = Vec::new();
    for theme in Theme::ALL {
        let home = home::Home::new(theme);
        // The same look, in the font of the tests.
        testing::update(|choice| {
            *choice = Choice {
                theme,
                ..Choice::default()
            };
        });
        let actual = testing::Frame {
            width: home::WINDOW.width as u32,
            height: home::WINDOW.height as u32,
            rgba: testing::pixels(home.view(), home::WINDOW, 1.0),
        };
        let name = format!("theme-{}", theme.name().to_lowercase());
        failures.extend(references.check(&name, &actual).err());
    }
    testing::rebuild();
    assert!(failures.is_empty(), "{failures:#?}");
}
