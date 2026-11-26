//! Every named, deterministic state of every screen: the registry behind
//! `app_desktop --scenario <name>`, `--list` and `tools/snap.py`.
//!
//! Each screen owns its cases in `<screen>/scenarios.rs` (data, focus, open popups) and
//! implements [`Scenario`] for them; this file only chains the lists.

use gpui_kit::{AnyView, App, Window};

/// Window sizes shared by all screens (the minimum is `app_ui::layout::MIN_*`).
pub const WIDE: (f32, f32) = (1120., 760.);
pub const NARROW: (f32, f32) = (820., 700.);
pub const MIN: (f32, f32) = (640., 560.);

pub trait Scenario: Sync {
    /// Lower-case, `-` separated; also the screenshot file name.
    fn name(&self) -> &'static str;
    /// One line, Vietnamese: what to look at.
    fn about(&self) -> &'static str;
    fn size(&self) -> (f32, f32);
    /// Builds the real screen in this state.
    fn open(&self, window: &mut Window, cx: &mut App) -> AnyView;
}

/// All scenarios, screen by screen, in a stable order.
pub fn all() -> impl Iterator<Item = &'static dyn Scenario> {
    let all = crate::todo::scenarios::ALL
        .iter()
        .map(|s| s as &dyn Scenario);
    // Another screen: `let all = all.chain(<screen>::scenarios::ALL.iter().map(|s| s as &dyn Scenario));`
    all
}

pub fn find(name: &str) -> Option<&'static dyn Scenario> {
    all().find(|s| s.name() == name)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    #[test]
    fn names_are_unique_and_file_safe() {
        let mut seen = HashSet::new();
        for s in super::all() {
            assert!(seen.insert(s.name()), "duplicate {}", s.name());
            assert!(
                s.name()
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{}",
                s.name()
            );
            assert!(
                s.size().0 >= 640. && s.size().1 >= 520.,
                "{} below window minimum",
                s.name()
            );
        }
    }
}
