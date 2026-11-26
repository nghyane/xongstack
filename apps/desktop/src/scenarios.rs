//! Named, deterministic app states for screenshots and review.
//!
//! `app_desktop --scenario <name> [--theme light|dark]` opens the real screen in that
//! state. `tools/snap.py` captures every scenario in both themes, so adding a state to
//! review = adding one entry to `ALL`.

use app_core::TodoStore;

use crate::todo::{Filter, InitialFocus, TodoModel, model::SAMPLE_TASKS};

pub struct Scenario {
    pub name: &'static str,
    pub about: &'static str,
    pub size: (f32, f32),
    /// Data before the screen subscribes.
    pub seed: fn(&TodoStore),
    /// UI state after the screen exists (store changes here arrive as diffs).
    pub setup: fn(&TodoStore, &mut TodoModel) -> Ui,
}

/// View-only state the model does not own.
#[derive(Default)]
pub struct Ui {
    pub composer: &'static str,
    pub focus: InitialFocus,
    /// Open the command palette with this query.
    pub palette: Option<&'static str>,
    /// Start renaming the selected row.
    pub rename: bool,
}

pub const WIDE: (f32, f32) = (1120., 760.);
const NARROW: (f32, f32) = (820., 700.);
const MIN: (f32, f32) = (640., 560.);

/// The app's normal starting data (also used by a plain `cargo run`).
pub fn seed_default(store: &TodoStore) {
    for title in [
        "Đọc kiến trúc Element X",
        "Viết Rust core trước",
        "Hoàn thiện giao diện desktop",
        "Chuẩn bị demo cho đội",
    ] {
        store.add(title).expect("seed data is valid");
    }
    let items = store.items();
    store.toggle(items[0].id).expect("seeded");
    store.toggle_important(items[1].id).expect("seeded");
}

fn seed_many(store: &TodoStore) {
    seed_default(store);
    for t in SAMPLE_TASKS {
        store.add(t).expect("valid");
    }
    for t in [
        "Dọn backlog",
        "Viết release notes",
        "Kiểm tra trợ năng",
        "Đo hiệu năng cuộn",
        "Cập nhật tài liệu",
    ] {
        store.add(t).expect("valid");
    }
    let items = store.items();
    for i in [4, 6] {
        store.toggle(items[i].id).expect("seeded");
    }
    store.toggle_important(items[7].id).expect("seeded");
}

fn none(_: &TodoStore, _: &mut TodoModel) -> Ui {
    Ui::default()
}

fn select_second(m: &mut TodoModel) {
    m.move_selection(1);
    m.move_selection(1);
}

pub const ALL: &[Scenario] = &[
    Scenario {
        name: "default",
        about: "Dữ liệu mặc định",
        size: WIDE,
        seed: seed_default,
        setup: none,
    },
    Scenario {
        name: "empty",
        about: "Chưa có việc nào",
        size: WIDE,
        seed: |_| {},
        setup: none,
    },
    Scenario {
        name: "many",
        about: "Nhiều việc, có cuộn",
        size: WIDE,
        seed: seed_many,
        setup: none,
    },
    Scenario {
        name: "long-titles",
        about: "Tiêu đề dài bị cắt, không đẩy nút",
        size: WIDE,
        seed: |s| {
            seed_default(s);
            s.add("Một tiêu đề rất dài để kiểm tra việc cắt chữ bằng dấu ba chấm khi vượt quá chiều rộng của cột danh sách công việc").expect("valid");
            let id = s.items()[4].id;
            s.toggle_important(id).expect("seeded");
        },
        setup: none,
    },
    Scenario {
        name: "completed-collapsed",
        about: "Nhóm Đã xong thu gọn",
        size: WIDE,
        seed: seed_default,
        setup: |_, m| {
            m.show_completed = false;
            Ui::default()
        },
    },
    Scenario {
        name: "filter-important",
        about: "Danh sách Quan trọng",
        size: WIDE,
        seed: seed_default,
        setup: |_, m| {
            m.set_filter(Filter::Important);
            Ui::default()
        },
    },
    Scenario {
        name: "filter-active-empty",
        about: "Đang làm, đã xong hết → empty state",
        size: WIDE,
        seed: |s| {
            seed_default(s);
            for t in s.items() {
                if !t.done {
                    s.toggle(t.id).expect("seeded");
                }
            }
        },
        setup: |_, m| {
            m.set_filter(Filter::Active);
            Ui::default()
        },
    },
    Scenario {
        name: "typing",
        about: "Ô nhập focus, có chữ → nút Thêm",
        size: WIDE,
        seed: seed_default,
        setup: |_, _| Ui {
            composer: "Mua sữa",
            focus: InitialFocus::Composer,
            ..Ui::default()
        },
    },
    Scenario {
        name: "error",
        about: "Thêm việc rỗng → viền + chữ lỗi",
        size: WIDE,
        seed: seed_default,
        setup: |s, m| {
            m.added(s.add(""));
            Ui::default()
        },
    },
    Scenario {
        name: "toast",
        about: "Vừa xoá → toast Hoàn tác",
        size: WIDE,
        seed: seed_default,
        setup: |s, m| {
            let id = s.items()[2].id;
            if let Ok(removal) = s.remove(id) {
                m.deleted(removal);
            }
            Ui::default()
        },
    },
    Scenario {
        name: "selected",
        about: "Hàng đang chọn (danh sách có focus) hiện hành động",
        size: WIDE,
        seed: seed_default,
        setup: |_, m| {
            select_second(m);
            Ui {
                focus: InitialFocus::List,
                ..Ui::default()
            }
        },
    },
    Scenario {
        name: "rename",
        about: "Đang sửa tên tại chỗ",
        size: WIDE,
        seed: seed_default,
        setup: |_, m| {
            select_second(m);
            Ui {
                focus: InitialFocus::List,
                rename: true,
                ..Ui::default()
            }
        },
    },
    Scenario {
        name: "palette",
        about: "Bảng lệnh (Ctrl K)",
        size: WIDE,
        seed: seed_default,
        setup: |_, m| {
            select_second(m);
            Ui {
                focus: InitialFocus::List,
                palette: Some(""),
                ..Ui::default()
            }
        },
    },
    Scenario {
        name: "palette-search",
        about: "Bảng lệnh, tìm không dấu",
        size: WIDE,
        seed: seed_default,
        setup: |_, m| {
            select_second(m);
            Ui {
                focus: InitialFocus::List,
                palette: Some("xoa"),
                ..Ui::default()
            }
        },
    },
    Scenario {
        name: "search-task",
        about: "Tìm việc không dấu: việc trước, lệnh sau",
        size: WIDE,
        seed: seed_default,
        setup: |_, _| Ui {
            palette: Some("viet"),
            ..Ui::default()
        },
    },
    Scenario {
        name: "narrow",
        about: "< 860px: sidebar icon",
        size: NARROW,
        seed: seed_default,
        setup: none,
    },
    Scenario {
        name: "minimum",
        about: "Kích thước tối thiểu",
        size: MIN,
        seed: seed_default,
        setup: none,
    },
];

pub fn find(name: &str) -> Option<&'static Scenario> {
    ALL.iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::ALL;
    use std::collections::HashSet;

    #[test]
    fn names_are_unique_and_file_safe() {
        let mut seen = HashSet::new();
        for s in ALL {
            assert!(seen.insert(s.name), "duplicate {}", s.name);
            assert!(
                s.name.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "{}",
                s.name
            );
            assert!(
                s.size.0 >= 640. && s.size.1 >= 520.,
                "{} below window minimum",
                s.name
            );
        }
    }

    #[test]
    fn every_seed_and_setup_runs() {
        for s in ALL {
            let store = app_core::TodoStore::new();
            (s.seed)(&store);
            let mut model = crate::todo::TodoModel::new(store.items());
            let _ = (s.setup)(&store, &mut model);
        }
    }
}
