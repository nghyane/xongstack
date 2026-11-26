#!/usr/bin/env python3
"""Adds a desktop screen with the standard structure, wired into the app and the scenarios.

    python3 -I scripts/new-screen.py settings "Cài đặt"

Creates (and refuses to overwrite):
    spec/screens/<name>.md                   behaviour, keys, motion, sizes: fill in first
    apps/desktop/src/<name>/mod.rs
    apps/desktop/src/<name>/model.rs         state + decisions, no GPUI, with a test
    apps/desktop/src/<name>/view.rs          composes app_ui components only
    apps/desktop/src/<name>/scenarios.rs     "<name>" and "<name>-empty" for snap.py
and fills the `@new-screen` markers in main.rs, app.rs (Route, AppRoot) and scenarios.rs.
Then: cargo test -p app_desktop, python3 -I tools/snap.py <name> <name>-empty,
and `app_desktop --screen <name>`. iOS / Android: follow apps/*/AGENTS.md (a screen there
is State + ViewModel/Presenter + View, like TodoList).
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "apps/desktop/src"


def insert_before_marker(path: Path, marker: str, line: str) -> None:
    """Inserts `line` (same indentation as the marker) above `// @new-screen: <marker>`."""
    text = path.read_text()
    m = re.search(rf"^([ \t]*)// @new-screen: {re.escape(marker)}\b.*$", text, re.M)
    if not m:
        sys.exit(f"{path.relative_to(ROOT)}: marker '@new-screen: {marker}' not found")
    indent = m.group(1)
    path.write_text(text[: m.start()] + indent + line + "\n" + text[m.start() :])


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    name, title = sys.argv[1], sys.argv[2]
    if not re.fullmatch(r"[a-z][a-z0-9_]*", name) or name in {"todo", "app", "scenarios", "project", "commands"}:
        sys.exit("name: lower_snake_case, not an existing module (e.g. settings, project_list)")
    ty = "".join(part.capitalize() for part in name.split("_"))  # Settings, ProjectList
    kebab = name.replace("_", "-")
    var = name

    files = {
        ROOT / f"spec/screens/{kebab}.md": f"""# Màn hình: {title}

> Viết phần này trước khi code (AGENTS.md › Một tính năng mới).

## Mục đích
Người dùng đến đây để làm gì? Khoảnh khắc quan trọng nhất là gì?

## Nội dung và thứ tự
1. Thanh trên: tên app.
2. Tiêu đề "{title}" + phụ đề.
3. …

## Hành vi
| Thao tác | Kết quả |
|---|---|
| … | … |

## Phím
Mọi thao tác là một `Command` (`apps/desktop/src/commands.rs`). Phím một ký tự chỉ khi danh sách có focus.

## Trạng thái cần chụp (scenario)
`{kebab}` (có dữ liệu), `{kebab}-empty` (trống); thêm: lỗi, chữ dài, cửa sổ hẹp.

## Co giãn
Tối thiểu 640×520; dưới 860 px chỉ giảm lề.
""",
        SRC / f"{name}/mod.rs": f"""//! {title} screen (spec: spec/screens/{kebab}.md).
//!
//! - `model.rs`: state + decisions, no GPUI — unit-tested.
//! - `view.rs`: composition of `app_ui` components only.
//! - `scenarios.rs`: named states of this screen for screenshots.

pub mod model;
pub mod scenarios;
pub mod view;

pub use model::{ty}Model;
pub use view::{ty}Screen;
""",
        SRC / f"{name}/model.rs": f"""//! {title}: what the screen shows and decides. No GPUI types; tested below.

#[derive(Clone, Debug, Default)]
pub struct {ty}Model {{
    pub items: Vec<String>,
}}

impl {ty}Model {{
    pub fn new(items: Vec<String>) -> Self {{
        Self {{ items }}
    }}

    pub fn title(&self) -> &'static str {{
        "{title}"
    }}

    /// Short, warm, decisive (docs/BRAND.md › Giọng văn).
    pub fn subtitle(&self) -> String {{
        match self.items.len() {{
            0 => "Chưa có gì".into(),
            n => format!("{{n}} mục"),
        }}
    }}
}}

#[cfg(test)]
mod tests {{
    use super::{ty}Model;

    #[test]
    fn subtitle_counts_items() {{
        assert_eq!({ty}Model::default().subtitle(), "Chưa có gì");
        assert_eq!({ty}Model::new(vec!["a".into()]).subtitle(), "1 mục");
    }}
}}
""",
        SRC / f"{name}/view.rs": f"""//! {title}: wiring + composition. Only `app_ui` components; no colours or sizes here.

use app_ui::{{AppBrand, AppShell, EmptyState, IconName, ListRow, PageHeader}};
use gpui_kit::*;

use super::model::{ty}Model;

pub struct {ty}Screen {{
    pub model: {ty}Model,
}}

impl {ty}Screen {{
    pub fn new(model: {ty}Model, _window: &mut Window, _cx: &mut Context<Self>) -> Self {{
        Self {{ model }}
    }}
}}

impl Render for {ty}Screen {{
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {{
        let m = &self.model;
        let body = if m.items.is_empty() {{
            EmptyState::new(IconName::Inbox, "Chưa có gì ở đây", "Nội dung sẽ hiện ở đây.")
                .into_any_element()
        }} else {{
            div()
                .children(
                    m.items
                        .iter()
                        .enumerate()
                        .map(|(i, title)| ListRow::new(i as u64, title.clone())),
                )
                .into_any_element()
        }};
        AppShell::new()
            .toolbar(AppBrand::new(crate::project::NAME), div())
            .header(PageHeader::new(m.title(), m.subtitle()))
            .child(body)
    }}
}}
""",
        SRC / f"{name}/scenarios.rs": f"""//! Named states of the {title} screen, for screenshots (registry: `crate::scenarios`).

use gpui_kit::{{AnyView, App, AppContext as _, Window}};

use super::{{{ty}Model, {ty}Screen}};
use crate::scenarios::{{Scenario, WIDE}};

pub struct {ty}Scenario {{
    pub name: &'static str,
    pub about: &'static str,
    pub size: (f32, f32),
    pub model: fn() -> {ty}Model,
}}

impl Scenario for {ty}Scenario {{
    fn name(&self) -> &'static str {{
        self.name
    }}
    fn about(&self) -> &'static str {{
        self.about
    }}
    fn size(&self) -> (f32, f32) {{
        self.size
    }}
    fn open(&self, window: &mut Window, cx: &mut App) -> AnyView {{
        let model = (self.model)();
        cx.new(|cx| {ty}Screen::new(model, window, cx)).into()
    }}
}}

pub const ALL: &[{ty}Scenario] = &[
    {ty}Scenario {{
        name: "{kebab}",
        about: "{title}: có dữ liệu",
        size: WIDE,
        model: || {ty}Model::new(vec!["Mục thứ nhất".into(), "Mục thứ hai".into()]),
    }},
    {ty}Scenario {{
        name: "{kebab}-empty",
        about: "{title}: trống",
        size: WIDE,
        model: {ty}Model::default,
    }},
];
""",
    }
    for path in files:
        if path.exists():
            sys.exit(f"{path.relative_to(ROOT)} exists; pick another name")

    for path, content in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)

    main_rs, app_rs, reg_rs = SRC / "main.rs", SRC / "app.rs", SRC / "scenarios.rs"
    text = main_rs.read_text()
    if not re.search(r"^mod todo;$", text, re.M):
        sys.exit("main.rs: expected `mod todo;` to add the module next to it")
    main_rs.write_text(re.sub(r"^mod todo;$", f"mod todo;\nmod {name};", text, count=1, flags=re.M))

    insert_before_marker(app_rs, "route", f"{ty},")
    insert_before_marker(app_rs, "all", f"Route::{ty},")
    insert_before_marker(app_rs, "name", f'Route::{ty} => "{kebab}",')
    insert_before_marker(app_rs, "field", f"{var}: Entity<crate::{name}::{ty}Screen>,")
    insert_before_marker(
        app_rs, "init",
        f"let {var} = cx.new(|cx| crate::{name}::{ty}Screen::new(Default::default(), window, cx));",
    )
    insert_before_marker(app_rs, "build", f"{var},")
    insert_before_marker(app_rs, "render", f"Route::{ty} => self.{var}.clone().into_any_element(),")
    insert_before_marker(
        reg_rs, "scenarios",
        f"let all = all.chain(crate::{name}::scenarios::ALL.iter().map(|s| s as &dyn Scenario));",
    )

    for path in files:
        print(f"created {path.relative_to(ROOT)}")
    print("wired   apps/desktop/src/main.rs, app.rs, scenarios.rs")
    print(f"""next:
  1. fill in spec/screens/{kebab}.md
  2. cargo fmt --all && cargo test -p app_desktop
  3. python3 -I tools/snap.py {kebab} {kebab}-empty   (open the PNGs)
  4. cargo run -p app_desktop -- --screen {kebab}
  5. a way to get there: a Command in commands.rs and/or a NavItem (AppShell::sidebar)""")
    return 0


if __name__ == "__main__":
    sys.exit(main())
