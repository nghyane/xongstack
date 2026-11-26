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
}

/// Everything the view renders. Derived from the proxy; never edited by the view.
struct TodoListScreenViewState: Equatable {
    var items: [TodoItem] = []
    var filter: TodoFilter = .all
    var newTitle = "" // bound to the text field
    var errorMessage: String?
    var isImporting = false

    var visibleItems: [TodoItem] { items.filter(filter.matches) }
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
}
