import Combine
import Foundation

/// In-memory stand-in for previews and unit tests (no Rust needed).
/// Generate these with Sourcery `AutoMockable` once you have many protocols (Element X does).
@MainActor
final class TodoServiceProxyMock: TodoServiceProxyProtocol {
    let itemsPublisher: CurrentValueSubject<[TodoItem], Never>
    private var nextID: UInt64 = 100

    init(items: [TodoItem] = []) {
        itemsPublisher = .init(items)
    }

    func add(title: String) -> Result<TodoItem, TodoServiceProxyError> {
        let title = title.trimmingCharacters(in: .whitespaces)
        guard !title.isEmpty else { return .failure(.emptyTitle) }
        nextID += 1
        let item = TodoItem(id: nextID, title: title, done: false)
        itemsPublisher.value.append(item)
        return .success(item)
    }

    func toggle(id: UInt64) -> Result<TodoItem, TodoServiceProxyError> {
        guard let i = itemsPublisher.value.firstIndex(where: { $0.id == id }) else { return .failure(.notFound) }
        itemsPublisher.value[i].done.toggle()
        return .success(itemsPublisher.value[i])
    }

    func remove(id: UInt64) -> Result<Void, TodoServiceProxyError> {
        itemsPublisher.value.removeAll { $0.id == id }
        return .success(())
    }

    func clearCompleted() -> Int {
        let before = itemsPublisher.value.count
        itemsPublisher.value.removeAll(where: \.done)
        return before - itemsPublisher.value.count
    }

    func importSamples(count: Int) async -> Result<Int, TodoServiceProxyError> {
        for i in 1...max(count, 1) { _ = add(title: "Sample task \(i)") }
        return .success(count)
    }
}

extension TodoServiceProxyMock {
    static var preview: TodoServiceProxyMock {
        .init(items: [
            .init(id: 1, title: "Read Element X architecture", done: true),
            .init(id: 2, title: "Write the core first", done: false),
            .init(id: 3, title: "Ship iOS", done: false),
        ])
    }
}
