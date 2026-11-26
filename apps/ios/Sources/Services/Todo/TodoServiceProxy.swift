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

    /// Opens the list saved at `fileURL` (Application Support by default). An unreadable
    /// file is left untouched and this launch runs in memory, so nothing is overwritten.
    static func persistent(fileURL: URL = defaultFileURL) -> TodoServiceProxy {
        do {
            try FileManager.default.createDirectory(
                at: fileURL.deletingLastPathComponent(), withIntermediateDirectories: true)
            return TodoServiceProxy(service: try TodoService.open(path: fileURL.path))
        } catch {
            print("TodoServiceProxy: cannot open \(fileURL.path): \(error)")
            return TodoServiceProxy(service: TodoService())
        }
    }

    static var defaultFileURL: URL {
        URL.applicationSupportDirectory.appending(path: "todos.json")
    }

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

    /// A failed save removes nothing (the core saves before it changes the list), so 0 is accurate.
    func clearCompleted() -> Int {
        guard let removal = try? service.clearCompleted() else { return 0 }
        lastRemoval = removal
        return Int(removal.count())
    }

    func undoLastRemoval() {
        guard let removal = lastRemoval else { return }
        // Rows come back through the diff stream. If saving fails the token is kept,
        // so Undo can be tried again.
        if (try? service.restore(removal: removal)) != nil {
            lastRemoval = nil
        }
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
