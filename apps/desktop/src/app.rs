//! The window's root in the normal app: owns the screens and shows the current one.
//!
//! Screens are built once and kept, so switching back keeps their state. To add a
//! screen run `python3 -I scripts/new-screen.py <name> "<Tiêu đề>"`; it fills in the
//! `@new-screen` markers below. How the user moves between screens (sidebar, palette
//! command) is a product decision: call `AppRoot::show` from that control.

use std::sync::Arc;

use app_core::TodoStore;
use gpui_kit::*;

use crate::todo::TodoScreen;

/// Which screen is shown. `--screen <name>` opens the app on one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Todo,
    // @new-screen: route
}

impl Route {
    pub const ALL: &[Route] = &[
        Route::Todo,
        // @new-screen: all
    ];

    pub fn name(self) -> &'static str {
        match self {
            Route::Todo => "todo",
            // @new-screen: name
        }
    }

    pub fn parse(name: &str) -> Option<Route> {
        Self::ALL.iter().copied().find(|r| r.name() == name)
    }
}

pub struct AppRoot {
    route: Route,
    todo: Entity<TodoScreen>,
    // @new-screen: field
}

impl AppRoot {
    /// `open_failed`: the saved list could not be read; the todo screen says so.
    pub fn new(
        route: Route,
        store: Arc<TodoStore>,
        open_failed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let todo = cx.new(|cx| {
            let mut screen = TodoScreen::new(store, window, cx);
            if open_failed {
                screen.show_open_error(cx);
            }
            screen
        });
        // @new-screen: init
        Self {
            route,
            todo,
            // @new-screen: build
        }
    }

    /// Switches the visible screen (for the navigation control, when there is one).
    #[allow(dead_code)]
    pub fn show(&mut self, route: Route, cx: &mut Context<Self>) {
        self.route = route;
        cx.notify();
    }
}

impl Render for AppRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        match self.route {
            Route::Todo => self.todo.clone().into_any_element(),
            // @new-screen: render
        }
    }
}

/// Hosts a scenario's screen (any view) as a window root.
pub struct Host(pub AnyView);

impl Render for Host {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::Route;

    #[test]
    fn route_names_round_trip() {
        for &r in Route::ALL {
            assert_eq!(Route::parse(r.name()), Some(r));
        }
    }
}
