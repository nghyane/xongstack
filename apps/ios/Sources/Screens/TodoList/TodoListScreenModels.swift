import Foundation
import AppCoreFFI

/// Smart lists from spec/screens/todo-list.md (pure UI, no core change).
enum TodoFilter: CaseIterable, Hashable {
    case all, active, important, completed

    var title: String {
        switch self {
        case .all: "Tất cả"
        case .active: "Đang làm"
        case .important: "Quan trọng"
        case .completed: "Đã xong"
        }
    }

    /// Chip icon (same as the desktop sidebar).
    var icon: DSIconName {
        switch self {
        case .all: .inbox
        case .active: .circle
        case .important: .star
        case .completed: .circleCheck
        }
    }

    func matches(_ item: TodoItem) -> Bool {
        switch self {
        case .all: true
        case .active: !item.done
        case .important: item.important
        case .completed: item.done
        }
    }

    /// (title, message, icon) for the empty state. Copy = desktop `Filter::empty_copy`,
    /// except "Tất cả": the composer is *below* on iOS and the return key reads "Xong".
    var emptyState: (String, String, DSIconName) {
        switch self {
        case .all: ("Bắt đầu từ một việc nhỏ", "Gõ vào ô bên dưới rồi nhấn Xong.", .sparkles)
        case .active: ("Xong hết rồi", "Nghỉ tay chút đi.", .partyPopper)
        case .important: ("Chưa có việc quan trọng", "Gắn sao để việc gấp nổi lên đây.", .star)
        case .completed: ("Chưa xong việc nào", "Tick một việc — nhẹ cả người.", .listTodo)
        }
    }

    /// Lists that show finished items in a collapsible group at the bottom.
    var groupsCompleted: Bool { self == .all || self == .important }
}

struct TodoToast: Equatable, Identifiable {
    let id = UUID()
    let message: String
    /// Offers "Hoàn tác".
    let canUndo: Bool
    /// Something went wrong: the alert icon, not the trash icon.
    var problem = false
    /// Stays until another toast replaces it (nothing is being saved).
    var sticky = false
}

/// Everything the view renders. Derived from the proxy; never edited by the view
/// (except the two text-field bindings).
struct TodoListScreenViewState: Equatable {
    var items: [TodoItem] = []
    var filter: TodoFilter = .all
    var newTitle = "" // bound to the composer
    var errorMessage: String?
    var isImporting = false
    var showCompleted = true
    var toast: TodoToast?
    /// Just-completed rows stay in the open group briefly (see spec: motion "settle").
    var settling: Set<UInt64> = []

    /// Row being renamed inline, its draft title (bound to the row's text field) and the
    /// validation error shown under it.
    var editingID: UInt64?
    var editingTitle = ""
    var editError: String?

    var visibleItems: [TodoItem] { items.filter(filter.matches) }
    /// Rows in the main group (open items, plus finished ones still settling).
    var openItems: [TodoItem] {
        filter.groupsCompleted ? visibleItems.filter { !$0.done || settling.contains($0.id) } : visibleItems
    }
    /// Rows in the collapsible "Đã xong" group (empty when the filter does not group).
    var completedItems: [TodoItem] {
        filter.groupsCompleted ? visibleItems.filter { $0.done && !settling.contains($0.id) } : []
    }
    var doneCount: Int { items.filter(\.done).count }
    var remainingCount: Int { items.count - doneCount }
    /// Share of finished items; nil when the list is empty (a 0% ring says nothing).
    var progress: Double? { items.isEmpty ? nil : Double(doneCount) / Double(items.count) }
    /// Header line under the title (desktop `TodoModel::header`).
    var subtitle: String {
        switch (remainingCount, doneCount) {
        case (0, 0): "Chưa có việc nào"
        case (0, let done): "Xong cả \(done) việc"
        case (let remaining, 0): "Còn \(remaining) việc"
        case (let remaining, let done): "Còn \(remaining) việc · xong \(done)"
        }
    }
    /// "Đang làm" with at least one finished task: its empty state celebrates
    /// (desktop `TodoModel::celebrates`).
    var celebrates: Bool { filter == .active && doneCount > 0 }
    func count(_ filter: TodoFilter) -> Int { items.filter(filter.matches).count }
}

/// Everything the user can do on this screen.
enum TodoListScreenViewAction {
    case add
    case selectFilter(TodoFilter)
    case toggle(id: UInt64)
    case toggleImportant(id: UInt64)
    case remove(id: UInt64)
    case clearCompleted
    case importSamples
    case undo
    case dismissToast
    case toggleCompletedGroup
    /// Tap on a title / "Sửa tên việc": edit that row in place.
    case beginRename(id: UInt64)
    /// Return in the row's field: save; on a validation error keep editing and show it.
    case commitRename
    /// Explicit cancel: keep the old title.
    case cancelRename
    /// The row's field lost focus: keep a valid edit, drop an invalid one. An error that is
    /// already on screen (failed Return) stays until the user edits the title or cancels.
    case endRename(id: UInt64)
}
