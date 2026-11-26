import Combine
import Foundation
import AppCoreFFI

/// App-facing todo API. Views and view models only ever see this protocol,
/// never the generated `TodoService` (so they can be tested/previewed without Rust).
@MainActor
protocol TodoServiceProxyProtocol: AnyObject {
    /// Current list; emits the full list after every batch of Rust diffs.
    var itemsPublisher: CurrentValueSubject<[TodoItem], Never> { get }
    /// The saved list could not be read at launch (left untouched): this session is not saved.
    var openFailed: Bool { get }

    func add(title: String) -> Result<TodoItem, TodoServiceProxyError>
    func toggle(id: UInt64) -> Result<TodoItem, TodoServiceProxyError>
    func toggleImportant(id: UInt64) -> Result<TodoItem, TodoServiceProxyError>
    /// Renames an item. Same validation as `add` (trimmed, not empty, not too long).
    func rename(id: UInt64, title: String) -> Result<TodoItem, TodoServiceProxyError>
    /// Removes an item; the proxy keeps an undo token for `undoLastRemoval()`.
    func remove(id: UInt64) -> Result<Void, TodoServiceProxyError>
    /// Removes finished items and returns how many were removed (undoable).
    func clearCompleted() -> Result<Int, TodoServiceProxyError>
    /// Restores what the last `remove` / `clearCompleted` took out; success if there was
    /// nothing to undo. On failure the token is kept, so Undo can be tried again.
    func undoLastRemoval() -> Result<Void, TodoServiceProxyError>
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

extension TodoItem: @retroactive Identifiable {}
