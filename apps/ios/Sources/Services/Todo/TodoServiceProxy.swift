import Combine
import Foundation

/// Wraps the Rust `TodoService` (uniffi). Keeps a Swift mirror of the list by
/// applying `TodoListUpdate` diffs, and maps FFI errors to `TodoServiceProxyError`.
@MainActor
final class TodoServiceProxy: TodoServiceProxyProtocol {
    private let service: TodoService
    /// Keep alive: dropping it (when the proxy is freed) cancels the Rust subscription.
    private var listHandle: TaskHandle?
    private var lastRemoval: TodoRemoval?

    let itemsPublisher = CurrentValueSubject<[TodoItem], Never>([])

    init(service: TodoService = TodoService()) {
        self.service = service
        listHandle = service.subscribe(listener: SDKListener.onMainActor { [weak self] updates in
            guard let self else { return }
            var items = itemsPublisher.value
            for update in updates { items.apply(update) }
            itemsPublisher.send(items)
        })
    }

    func add(title: String) -> Result<TodoItem, TodoServiceProxyError> {
        Result { try service.add(title: title) }.mapError(TodoServiceProxyError.init)
    }

    func toggle(id: UInt64) -> Result<TodoItem, TodoServiceProxyError> {
        Result { try service.toggle(id: id) }.mapError(TodoServiceProxyError.init)
    }

    func toggleImportant(id: UInt64) -> Result<TodoItem, TodoServiceProxyError> {
        Result { try service.toggleImportant(id: id) }.mapError(TodoServiceProxyError.init)
    }

    func rename(id: UInt64, title: String) -> Result<TodoItem, TodoServiceProxyError> {
        Result { try service.rename(id: id, title: title) }.mapError(TodoServiceProxyError.init)
    }

    func remove(id: UInt64) -> Result<Void, TodoServiceProxyError> {
        Result { lastRemoval = try service.remove(id: id) }.mapError(TodoServiceProxyError.init)
    }

    func clearCompleted() -> Int {
        let removal = service.clearCompleted()
        lastRemoval = removal
        return Int(removal.count())
    }

    func undoLastRemoval() {
        guard let removal = lastRemoval else { return }
        lastRemoval = nil
        service.restore(removal: removal) // rows come back through the diff stream
    }

    func importSamples(count: Int) async -> Result<Int, TodoServiceProxyError> {
        do { return .success(Int(try await service.importSamples(count: UInt32(count)))) }
        catch { return .failure(TodoServiceProxyError(error)) }
    }
}

extension Array where Element == TodoItem {
    /// Applies one Rust `VectorDiff` (mirrored as `TodoListUpdate`).
    mutating func apply(_ update: TodoListUpdate) {
        switch update {
        case .append(let values): append(contentsOf: values)
        case .clear: removeAll()
        case .pushFront(let value): insert(value, at: 0)
        case .pushBack(let value): append(value)
        case .popFront: if !isEmpty { removeFirst() }
        case .popBack: if !isEmpty { removeLast() }
        case .insert(let index, let value): insert(value, at: Int(index))
        case .set(let index, let value): self[Int(index)] = value
        case .remove(let index): remove(at: Int(index))
        case .truncate(let length): removeLast(count - Int(length))
        case .reset(let values): self = values
        }
    }
}
