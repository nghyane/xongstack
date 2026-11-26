//! Every command the user can run, in one table: label, icon, group, shortcut hint and
//! when it is available. The palette, the context menu and the key bindings read it.
//! Add a feature = add a variant here and handle it in `TodoScreen::run`.

use app_core::{Todo, TodoId};
use app_ui::{IconName, ThemeMode};

use crate::todo::{Filter, TodoModel};

/// The label of a `secondary-` binding: ⌘ on macOS, Ctrl elsewhere.
macro_rules! mod_key {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("⌘", $key)
        } else {
            concat!("Ctrl ", $key)
        }
    };
}
pub(crate) use mod_key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    ShowList(Filter),
    NewTask,
    ToggleSelected,
    StarSelected,
    RenameSelected,
    DeleteSelected,
    ClearCompleted,
    Undo,
    Theme(ThemeMode),
    /// Debug builds only.
    AddSamples,
}

impl Command {
    /// Palette order.
    pub fn all() -> Vec<Command> {
        let mut out: Vec<Command> = Filter::ALL.into_iter().map(Command::ShowList).collect();
        out.extend([
            Command::NewTask,
            Command::ToggleSelected,
            Command::StarSelected,
            Command::RenameSelected,
            Command::DeleteSelected,
            Command::ClearCompleted,
            Command::Undo,
            Command::Theme(ThemeMode::System),
            Command::Theme(ThemeMode::Light),
            Command::Theme(ThemeMode::Dark),
        ]);
        if cfg!(debug_assertions) {
            out.push(Command::AddSamples);
        }
        out
    }

    pub fn group(self) -> &'static str {
        match self {
            Self::ShowList(_) => "Danh sách",
            Self::Theme(_) => "Giao diện",
            Self::AddSamples => "Phát triển",
            _ => "Thao tác",
        }
    }

    /// Label for the current state (e.g. "Bỏ gắn sao" when the selected task is starred).
    pub fn label(self, model: &TodoModel) -> String {
        self.label_for(model.selected_todo())
    }

    /// Label when acting on `selected` (context menus pass their row).
    pub fn label_for(self, selected: Option<&Todo>) -> String {
        match self {
            Self::ShowList(f) => format!("Mở “{}”", f.label()),
            Self::NewTask => "Thêm việc mới".into(),
            Self::ToggleSelected if selected.is_some_and(|t| t.done) => "Đánh dấu chưa xong".into(),
            Self::ToggleSelected => "Đánh dấu đã xong".into(),
            Self::StarSelected if selected.is_some_and(|t| t.important) => "Bỏ gắn sao".into(),
            Self::StarSelected => "Gắn sao".into(),
            Self::RenameSelected => "Sửa tên việc".into(),
            Self::DeleteSelected => "Xoá việc".into(),
            Self::ClearCompleted => "Xoá mọi việc đã xong".into(),
            Self::Undo => "Hoàn tác xoá".into(),
            Self::Theme(ThemeMode::System) => "Giao diện theo hệ thống".into(),
            Self::Theme(ThemeMode::Light) => "Giao diện sáng".into(),
            Self::Theme(ThemeMode::Dark) => "Giao diện tối".into(),
            Self::AddSamples => "Thêm việc mẫu".into(),
        }
    }

    /// Icon for the current state (one shape, one meaning: "un-star" is a crossed star).
    pub fn icon_for(self, selected: Option<&Todo>) -> IconName {
        match self {
            Self::ToggleSelected if selected.is_some_and(|t| t.done) => IconName::Circle,
            Self::StarSelected if selected.is_some_and(|t| t.important) => IconName::StarOff,
            _ => self.icon(),
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Self::ShowList(f) => list_icon(f),
            Self::NewTask => IconName::Plus,
            Self::ToggleSelected => IconName::CircleCheck,
            Self::StarSelected => IconName::Star,
            Self::RenameSelected => IconName::Pencil,
            Self::DeleteSelected | Self::ClearCompleted => IconName::Trash,
            Self::Undo => IconName::Undo2,
            Self::Theme(ThemeMode::System) => IconName::Monitor,
            Self::Theme(ThemeMode::Light) => IconName::Sun,
            Self::Theme(ThemeMode::Dark) => IconName::Moon,
            Self::AddSamples => IconName::Sparkles,
        }
    }

    /// Shortcut shown next to the command (bound in `todo::view::bind_keys`).
    pub fn keys(self) -> Option<&'static str> {
        Some(match self {
            Self::ShowList(Filter::All) => mod_key!("1"),
            Self::ShowList(Filter::Active) => mod_key!("2"),
            Self::ShowList(Filter::Important) => mod_key!("3"),
            Self::ShowList(Filter::Completed) => mod_key!("4"),
            Self::NewTask => mod_key!("N"),
            Self::ToggleSelected => "Space",
            Self::StarSelected => "S",
            Self::RenameSelected => "Enter",
            Self::DeleteSelected => "Delete",
            Self::Undo => mod_key!("Z"),
            _ => return None,
        })
    }

    pub fn enabled(self, model: &TodoModel) -> bool {
        match self {
            Self::ShowList(f) => model.filter != f,
            Self::ToggleSelected
            | Self::StarSelected
            | Self::RenameSelected
            | Self::DeleteSelected => model.selected_todo().is_some(),
            Self::ClearCompleted => model.can_clear_completed(),
            Self::Undo => model.toast.as_ref().is_some_and(|t| t.removal.is_some()),
            _ => true,
        }
    }
}

pub fn list_icon(f: Filter) -> IconName {
    match f {
        Filter::All => IconName::Inbox,
        Filter::Active => IconName::Circle,
        Filter::Important => IconName::Star,
        Filter::Completed => IconName::CircleCheck,
    }
}

/// One result in the palette: a task to reveal, or a command to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Task {
        id: TodoId,
        title: String,
        done: bool,
    },
    Run(Command),
}

impl Entry {
    pub fn group(&self) -> &'static str {
        match self {
            Self::Task { .. } => "Việc",
            Self::Run(c) => c.group(),
        }
    }
}

/// Most tasks shown for a query (the palette is for jumping, not for listing).
pub const MAX_TASKS: usize = 6;

/// Search: with a query, matching tasks first, then matching commands; without one,
/// just the commands. Every word must match, ignoring case and Vietnamese diacritics
/// ("xoa" finds "Xoá", "mua sua" finds "Mua sữa"). Unavailable commands are hidden.
pub fn search(query: &str, model: &TodoModel) -> Vec<Entry> {
    let words: Vec<String> = fold(query).split_whitespace().map(str::to_owned).collect();
    let matches = |text: &str| {
        let hay = fold(text);
        words.iter().all(|w| hay.contains(w.as_str()))
    };
    let mut out: Vec<Entry> = Vec::new();
    if !words.is_empty() {
        out.extend(
            model
                .todos()
                .filter(|t| matches(&t.title))
                .take(MAX_TASKS)
                .map(|t| Entry::Task {
                    id: t.id,
                    title: t.title.clone(),
                    done: t.done,
                }),
        );
    }
    out.extend(
        Command::all()
            .into_iter()
            .filter(|c| c.enabled(model))
            .filter(|c| matches(&format!("{} {}", c.label(model), c.group())))
            .map(Entry::Run),
    );
    out
}

/// Lowercase and strip Vietnamese diacritics. Lowercasing first means every capital
/// (Ý, Ì, Ồ…) goes through the same table as its small letter.
pub fn fold(s: &str) -> String {
    const GROUPS: [(&str, char); 7] = [
        ("àáảãạăằắẳẵặâầấẩẫậ", 'a'),
        ("èéẻẽẹêềếểễệ", 'e'),
        ("ìíỉĩị", 'i'),
        ("òóỏõọôồốổỗộơờớởỡợ", 'o'),
        ("ùúủũụưừứửữự", 'u'),
        ("ỳýỷỹỵ", 'y'),
        ("đ", 'd'),
    ];
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|ch| {
            GROUPS
                .iter()
                .find(|(set, _)| set.contains(ch))
                .map(|(_, base)| *base)
                .unwrap_or(ch)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Command, Entry, fold, search};
    use crate::todo::{Filter, TodoModel};
    use app_core::TodoStore;

    fn model_with(titles: &[&str]) -> (TodoStore, TodoModel) {
        let store = TodoStore::new();
        for t in titles {
            store.add(t).unwrap();
        }
        let model = TodoModel::new(store.items());
        (store, model)
    }

    #[test]
    fn folding_ignores_case_and_diacritics() {
        assert_eq!(fold("Xoá việc ĐÃ XONG"), "xoa viec da xong");
        assert_eq!(
            fold("Ý TƯỞNG ÍT ỎI"),
            "y tuong it oi",
            "capital I and Y too"
        );
    }

    #[test]
    fn search_matches_every_word_without_diacritics() {
        let (_, mut model) = model_with(&["a"]);
        model.selected = Some(model.navigable_ids()[0]);
        assert_eq!(
            search("xoa viec", &model),
            vec![Entry::Run(Command::DeleteSelected)]
        );
        assert!(
            search("giao dien toi", &model)
                .contains(&Entry::Run(Command::Theme(app_ui::ThemeMode::Dark)))
        );
    }

    #[test]
    fn unavailable_commands_are_hidden() {
        let (_, model) = model_with(&["a"]);
        let all = search("", &model);
        let has = |c: Command| all.contains(&Entry::Run(c));
        assert!(!has(Command::DeleteSelected), "nothing selected");
        assert!(!has(Command::ShowList(Filter::All)), "already there");
        assert!(!has(Command::Undo), "nothing to undo");
        assert!(!has(Command::ClearCompleted), "nothing done");
    }

    #[test]
    fn query_finds_tasks_first_without_diacritics() {
        let (store, model) = model_with(&["Mua sữa", "Viết test", "Mua bánh mì"]);
        let found = search("mua", &model);
        let titles: Vec<&str> = found
            .iter()
            .filter_map(|e| match e {
                Entry::Task { title, .. } => Some(title.as_str()),
                Entry::Run(_) => None,
            })
            .collect();
        assert_eq!(titles, ["Mua sữa", "Mua bánh mì"]);
        assert!(
            matches!(found[0], Entry::Task { .. }),
            "tasks come before commands"
        );
        assert_eq!(
            search("sua", &model)[0],
            Entry::Task {
                id: store.items()[0].id,
                title: "Mua sữa".into(),
                done: false
            }
        );
        assert!(
            search("", &model)
                .iter()
                .all(|e| matches!(e, Entry::Run(_))),
            "no query: commands only"
        );
    }

    #[test]
    fn labels_follow_the_selected_task() {
        let (store, mut model) = model_with(&["a"]);
        let id = store.items()[0].id;
        store.toggle_important(id).unwrap();
        let model2 = TodoModel::new(store.items());
        model.selected = Some(id);
        assert_eq!(Command::StarSelected.label(&model), "Gắn sao");
        let mut model2 = model2;
        model2.selected = Some(id);
        assert_eq!(Command::StarSelected.label(&model2), "Bỏ gắn sao");
    }
}
