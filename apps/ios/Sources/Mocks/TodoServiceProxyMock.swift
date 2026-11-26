import Combine
import Foundation

/// In-memory stand-in for previews and unit tests (no Rust needed).
/// Generate these with Sourcery `AutoMockable` once you have many protocols (Element X does).
@MainActor
final class TodoServiceProxyMock: TodoServiceProxyProtocol {
    let itemsPublisher: CurrentValueSubject<[TodoItem], Never>
    private var nextID: UInt64 = 100
    private var lastRemoval: [(Int, TodoItem)]?

    init(items: [TodoItem] = []) {
        itemsPublisher = .init(items)
    }

    /// Same rule as the core (`validate_title`): trimmed, not empty, at most 200 characters.
    static let maxTitleLength = 200

    func add(title: String) -> Result<TodoItem, TodoServiceProxyError> {
        let title = title.trimmingCharacters(in: .whitespacesAndNewlines)
        if let error = Self.validationError(title) { return .failure(error) }
        nextID += 1
        let item = TodoItem(id: nextID, title: title, done: false, important: false)
        itemsPublisher.value.append(item)
        return .success(item)
    }

    func toggle(id: UInt64) -> Result<TodoItem, TodoServiceProxyError> {
        guard let i = itemsPublisher.value.firstIndex(where: { $0.id == id }) else { return .failure(.notFound) }
        itemsPublisher.value[i].done.toggle()
        return .success(itemsPublisher.value[i])
    }

    func toggleImportant(id: UInt64) -> Result<TodoItem, TodoServiceProxyError> {
        guard let i = itemsPublisher.value.firstIndex(where: { $0.id == id }) else { return .failure(.notFound) }
        itemsPublisher.value[i].important.toggle()
        return .success(itemsPublisher.value[i])
    }

    func rename(id: UInt64, title: String) -> Result<TodoItem, TodoServiceProxyError> {
        let title = title.trimmingCharacters(in: .whitespacesAndNewlines)
        if let error = Self.validationError(title) { return .failure(error) }
        guard let i = itemsPublisher.value.firstIndex(where: { $0.id == id }) else { return .failure(.notFound) }
        itemsPublisher.value[i].title = title
        return .success(itemsPublisher.value[i])
    }

    func remove(id: UInt64) -> Result<Void, TodoServiceProxyError> {
        guard let index = itemsPublisher.value.firstIndex(where: { $0.id == id }) else { return .failure(.notFound) }
        lastRemoval = [(index, itemsPublisher.value.remove(at: index))]
        return .success(())
    }

    func clearCompleted() -> Int {
        lastRemoval = itemsPublisher.value.enumerated().filter { $0.element.done }.map { ($0.offset, $0.element) }
        itemsPublisher.value.removeAll(where: \.done)
        return lastRemoval?.count ?? 0
    }

    func undoLastRemoval() {
        for (index, item) in lastRemoval ?? [] {
            itemsPublisher.value.insert(item, at: min(index, itemsPublisher.value.count))
        }
        lastRemoval = nil
    }

    func importSamples(count: Int) async -> Result<Int, TodoServiceProxyError> {
        for i in 1...max(count, 1) { _ = add(title: "Việc mẫu \(i)") }
        return .success(count)
    }

    private static func validationError(_ trimmedTitle: String) -> TodoServiceProxyError? {
        if trimmedTitle.isEmpty { return .emptyTitle }
        if trimmedTitle.count > maxTitleLength { return .titleTooLong(max: maxTitleLength) }
        return nil
    }
}

extension TodoServiceProxyMock {
    static var preview: TodoServiceProxyMock {
        .init(items: [
            .init(id: 1, title: "Đọc kiến trúc Element X", done: true, important: false),
            .init(id: 2, title: "Viết Rust core trước", done: false, important: true),
            .init(id: 3, title: "Hoàn thiện giao diện iOS", done: false, important: false),
            .init(id: 4, title: "Đóng gói XCFramework cho iOS", done: false, important: true),
        ])
    }
}
