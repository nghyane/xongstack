//! The icon set: Lucide shapes (crates/ui/assets/icons, ISC) redrawn at one stroke weight
//! (stroke-width 2.25 in the 24 viewBox = 1.5px at 16px). The same set is in Android
//! res/drawable/ic_*.xml and iOS Assets.xcassets/Icons. Add an icon: the SVG here, a
//! variant + path below, and the same shape on both mobile apps.
#![allow(dead_code)]

/// One stroke weight everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconName {
    Inbox,
    Circle,
    Star,
    CircleCheck,
    Check,
    Trash,
    CircleAlert,
    Plus,
    Search,
    Moon,
    Sun,
    Monitor,
    SunMoon,
    Sparkles,
    PartyPopper,
    ListTodo,
    ChevronRight,
    ChevronDown,
    ArrowUp,
    Undo2,
    Pencil,
    Ellipsis,
    X,
    StarOff,
    StarFilled,
    CheckBold,
}

impl IconName {
    /// Every icon, in manifest order (gallery).
    pub const ALL: &[IconName] = &[
        Self::Inbox,
        Self::Circle,
        Self::Star,
        Self::CircleCheck,
        Self::Check,
        Self::Trash,
        Self::CircleAlert,
        Self::Plus,
        Self::Search,
        Self::Moon,
        Self::Sun,
        Self::Monitor,
        Self::SunMoon,
        Self::Sparkles,
        Self::PartyPopper,
        Self::ListTodo,
        Self::ChevronRight,
        Self::ChevronDown,
        Self::ArrowUp,
        Self::Undo2,
        Self::Pencil,
        Self::Ellipsis,
        Self::X,
        Self::StarOff,
        Self::StarFilled,
        Self::CheckBold,
    ];

    pub fn path(self) -> &'static str {
        match self {
            Self::Inbox => "icons/xong/inbox.svg",
            Self::Circle => "icons/xong/circle.svg",
            Self::Star => "icons/xong/star.svg",
            Self::CircleCheck => "icons/xong/circle-check.svg",
            Self::Check => "icons/xong/check.svg",
            Self::Trash => "icons/xong/trash.svg",
            Self::CircleAlert => "icons/xong/circle-alert.svg",
            Self::Plus => "icons/xong/plus.svg",
            Self::Search => "icons/xong/search.svg",
            Self::Moon => "icons/xong/moon.svg",
            Self::Sun => "icons/xong/sun.svg",
            Self::Monitor => "icons/xong/monitor.svg",
            Self::SunMoon => "icons/xong/sun-moon.svg",
            Self::Sparkles => "icons/xong/sparkles.svg",
            Self::PartyPopper => "icons/xong/party-popper.svg",
            Self::ListTodo => "icons/xong/list-todo.svg",
            Self::ChevronRight => "icons/xong/chevron-right.svg",
            Self::ChevronDown => "icons/xong/chevron-down.svg",
            Self::ArrowUp => "icons/xong/arrow-up.svg",
            Self::Undo2 => "icons/xong/undo-2.svg",
            Self::Pencil => "icons/xong/pencil.svg",
            Self::Ellipsis => "icons/xong/ellipsis.svg",
            Self::X => "icons/xong/x.svg",
            Self::StarOff => "icons/xong/star-off.svg",
            Self::StarFilled => "icons/xong/star-filled.svg",
            Self::CheckBold => "icons/xong/check-bold.svg",
        }
    }
}

/// Asset path → SVG, served by `theme::AppAssets`.
pub const SVGS: &[(&str, &str)] = &[
    (
        "icons/xong/inbox.svg",
        include_str!("../assets/icons/inbox.svg"),
    ),
    (
        "icons/xong/circle.svg",
        include_str!("../assets/icons/circle.svg"),
    ),
    (
        "icons/xong/star.svg",
        include_str!("../assets/icons/star.svg"),
    ),
    (
        "icons/xong/circle-check.svg",
        include_str!("../assets/icons/circle-check.svg"),
    ),
    (
        "icons/xong/check.svg",
        include_str!("../assets/icons/check.svg"),
    ),
    (
        "icons/xong/trash.svg",
        include_str!("../assets/icons/trash.svg"),
    ),
    (
        "icons/xong/circle-alert.svg",
        include_str!("../assets/icons/circle-alert.svg"),
    ),
    (
        "icons/xong/plus.svg",
        include_str!("../assets/icons/plus.svg"),
    ),
    (
        "icons/xong/search.svg",
        include_str!("../assets/icons/search.svg"),
    ),
    (
        "icons/xong/moon.svg",
        include_str!("../assets/icons/moon.svg"),
    ),
    (
        "icons/xong/sun.svg",
        include_str!("../assets/icons/sun.svg"),
    ),
    (
        "icons/xong/monitor.svg",
        include_str!("../assets/icons/monitor.svg"),
    ),
    (
        "icons/xong/sun-moon.svg",
        include_str!("../assets/icons/sun-moon.svg"),
    ),
    (
        "icons/xong/sparkles.svg",
        include_str!("../assets/icons/sparkles.svg"),
    ),
    (
        "icons/xong/party-popper.svg",
        include_str!("../assets/icons/party-popper.svg"),
    ),
    (
        "icons/xong/list-todo.svg",
        include_str!("../assets/icons/list-todo.svg"),
    ),
    (
        "icons/xong/chevron-right.svg",
        include_str!("../assets/icons/chevron-right.svg"),
    ),
    (
        "icons/xong/chevron-down.svg",
        include_str!("../assets/icons/chevron-down.svg"),
    ),
    (
        "icons/xong/arrow-up.svg",
        include_str!("../assets/icons/arrow-up.svg"),
    ),
    (
        "icons/xong/undo-2.svg",
        include_str!("../assets/icons/undo-2.svg"),
    ),
    (
        "icons/xong/pencil.svg",
        include_str!("../assets/icons/pencil.svg"),
    ),
    (
        "icons/xong/ellipsis.svg",
        include_str!("../assets/icons/ellipsis.svg"),
    ),
    ("icons/xong/x.svg", include_str!("../assets/icons/x.svg")),
    (
        "icons/xong/star-off.svg",
        include_str!("../assets/icons/star-off.svg"),
    ),
    (
        "icons/xong/star-filled.svg",
        include_str!("../assets/icons/star-filled.svg"),
    ),
    (
        "icons/xong/check-bold.svg",
        include_str!("../assets/icons/check-bold.svg"),
    ),
];
