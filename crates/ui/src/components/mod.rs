//! Public components. Each takes meaning (variant, state, content), never colours or
//! sizes; styling comes from `theme` (private) and `design/tokens.json`.
//! Catalogue: docs/DESIGN.md · live: `app_desktop --gallery [--theme light|dark]`.

mod button;
mod checkbox;
mod feedback;
mod field;
mod list;
mod palette;
mod shell;
mod text;

pub use button::{Button, ButtonSize, ButtonVariant, IconButton, Kbd, SearchField, Segmented};
pub use checkbox::Checkbox;
pub use feedback::{EmptyState, Fade, ProgressRing, Toast};
pub use field::{FieldState, TextField};
pub use list::{GroupHeader, ListRow, RowAnimation, RowMenu};
pub use palette::{CommandPalette, PaletteItem};
pub use shell::{AppBrand, AppShell, BrandMark, Chip, NavItem, PageHeader, Sidebar};
pub use text::{Icon, Label, Tone};

use gpui_kit::{App, ClickEvent, Window};

/// Click handler shared by interactive components.
pub(crate) type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
