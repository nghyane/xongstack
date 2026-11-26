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
    func remove(id: UInt64) -> Result<Void, TodoServiceProxyError>
    func clearCompleted() -> Int
    func importSamples(count: Int) async -> Result<Int, TodoServiceProxyError>
}

enum TodoServiceProxyError: Error, Equatable {
    case emptyTitle
    case titleTooLong(max: Int)
    case notFound
    case unknown(String)

    init(_ error: Error) {
        switch error as? TodoServiceError {
        case .EmptyTitle: self = .emptyTitle
        case .TitleTooLong(let max): self = .titleTooLong(max: Int(max))
        case .NotFound: self = .notFound
        case nil: self = .unknown(String(describing: error))
        }
    }
}

extension TodoItem: Identifiable {}
