//! Public components. Each takes meaning (role, state, content), never colours or
//! sizes; styling comes from `theme` (private) and `design/tokens.json`.
//! Catalogue with states: docs/DESIGN.md · live: `app_desktop --gallery`.

mod button;
mod checkbox;
mod feedback;
mod field;
mod layout;
mod list;
mod text;

pub use button::{Button, IconButton};
pub use checkbox::Checkbox;
pub use feedback::{EmptyState, Progress, Toast};
pub use field::{ComposerField, FieldState};
pub use layout::{Brand, Card, NavItem, Page, PageHeader, Sidebar};
pub use list::{Divider, ListFooter, ListRow, RowAnimation, SectionHeader};
pub use text::{Glyph, Label, Tone};

use gpui_kit::{App, ClickEvent, Window};

/// Click handler shared by interactive components.
pub(crate) type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
