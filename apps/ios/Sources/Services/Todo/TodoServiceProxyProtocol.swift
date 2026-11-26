import Combine
import Foundation

/// App-facing todo API. Views and view models only ever see this protocol,
/// never the generated `TodoService` (so they can be tested/previewed without Rust).
@MainActor
protocol TodoServiceProxyProtocol: AnyObject {
    /// Current list; emits the full list after every batch of Rust diffs.
    var itemsPublisher: CurrentValueSubject<[TodoItem], Never> { get }

    func add(title: String) -> Result<TodoItem, TodoServiceProxyError>
    func toggle(id: UInt64) -> Result<TodoItem, TodoServiceProxyError>
    func toggleImportant(id: UInt64) -> Result<TodoItem, TodoServiceProxyError>
    /// Renames an item. Same validation as `add` (trimmed, not empty, not too long).
    func rename(id: UInt64, title: String) -> Result<TodoItem, TodoServiceProxyError>
    /// Removes an item; the proxy keeps an undo token for `undoLastRemoval()`.
    func remove(id: UInt64) -> Result<Void, TodoServiceProxyError>
    /// Removes finished items and returns how many were removed (undoable).
    func clearCompleted() -> Int
    /// Restores what the last `remove` / `clearCompleted` took out. No-op if nothing to undo.
    func undoLastRemoval()
    func importSamples(count: Int) async -> Result<Int, TodoServiceProxyError>
}

enum TodoServiceProxyError: Error, Equatable {
    case emptyTitle
    case titleTooLong(max: Int)
    case notFound
    /// The change was not saved (the core changed nothing).
    case storage
    case unknown(String)

    init(_ error: Error) {
        switch error as? TodoServiceError {
        case .EmptyTitle: self = .emptyTitle
        case .TitleTooLong(let max): self = .titleTooLong(max: Int(max))
        case .NotFound: self = .notFound
        case .Storage: self = .storage
        case nil: self = .unknown(String(describing: error))
        }
    }
}

extension TodoItem: Identifiable {}
