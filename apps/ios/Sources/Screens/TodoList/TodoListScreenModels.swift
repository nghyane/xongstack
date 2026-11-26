import Foundation

/// Everything the view renders. Derived from the proxy; never edited by the view.
struct TodoListScreenViewState: Equatable {
    var items: [TodoItem] = []
    var newTitle = ""          // bound to the text field
    var errorMessage: String?
    var isImporting = false

    var remainingCount: Int { items.filter { !$0.done }.count }
}

/// Everything the user can do on this screen.
enum TodoListScreenViewAction {
    case add
    case toggle(id: UInt64)
    case remove(id: UInt64)
    case clearCompleted
    case importSamples
}
