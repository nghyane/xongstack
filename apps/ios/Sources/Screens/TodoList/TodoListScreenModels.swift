import Foundation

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

    var systemImage: String {
        switch self {
        case .all: "tray"
        case .active: "circle"
        case .important: "star"
        case .completed: "checkmark.circle"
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

    /// (title, message, SF Symbol) for the empty state.
    var emptyState: (String, String, String) {
        switch self {
        case .all: ("Chưa có công việc nào", "Thêm việc đầu tiên ở ô phía trên.", "sparkles")
        case .active: ("Không còn việc nào", "Bạn đã hoàn thành tất cả. Tuyệt vời!", "checkmark.circle")
        case .important: ("Chưa có việc quan trọng", "Gắn sao cho một việc để thấy nó ở đây.", "star")
        case .completed: ("Chưa xong việc nào", "Chạm vào vòng tròn khi bạn làm xong.", "checklist")
        }
    }

    /// Lists that show finished items in a collapsible group at the bottom.
    var groupsCompleted: Bool { self == .all || self == .important }
}

struct TodoToast: Equatable, Identifiable {
    let id = UUID()
    let message: String
    let canUndo: Bool
}

/// Everything the view renders. Derived from the proxy; never edited by the view.
struct TodoListScreenViewState: Equatable {
    var items: [TodoItem] = []
    var filter: TodoFilter = .all
    var newTitle = "" // bound to the text field
    var errorMessage: String?
    var isImporting = false
    var showCompleted = true
    var toast: TodoToast?
    /// Just-completed rows stay in the open group briefly (see spec: motion "settle").
    var settling: Set<UInt64> = []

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
    var progress: Double { items.isEmpty ? 0 : Double(doneCount) / Double(items.count) }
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
}
