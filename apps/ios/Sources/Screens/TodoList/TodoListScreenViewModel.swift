import Combine
import Foundation
import Observation

/// One-way data flow: View --send(action)--> ViewModel --calls--> Proxy (Rust)
///                    View <--state-------- ViewModel <--itemsPublisher--
@Observable
final class TodoListScreenViewModel {
    var state = TodoListScreenViewState()

    @ObservationIgnored private let todoService: TodoServiceProxyProtocol
    @ObservationIgnored private var cancellables = Set<AnyCancellable>()

    init(todoService: TodoServiceProxyProtocol) {
        self.todoService = todoService
        todoService.itemsPublisher
            .sink { [weak self] items in self?.state.items = items }
            .store(in: &cancellables)
    }

    func send(_ action: TodoListScreenViewAction) {
        switch action {
        case .add:
            switch todoService.add(title: state.newTitle) {
            case .success:
                state.newTitle = ""
                state.errorMessage = nil
            case .failure(let error):
                state.errorMessage = Self.message(for: error)
            }
        case .toggle(let id):
            _ = todoService.toggle(id: id)
        case .remove(let id):
            _ = todoService.remove(id: id)
        case .clearCompleted:
            _ = todoService.clearCompleted()
        case .importSamples:
            state.isImporting = true
            Task {
                if case .failure(let error) = await todoService.importSamples(count: 3) {
                    state.errorMessage = Self.message(for: error)
                }
                state.isImporting = false
            }
        }
    }

    private static func message(for error: TodoServiceProxyError) -> String {
        switch error {
        case .emptyTitle: "Please enter a title."
        case .titleTooLong(let max): "Title is too long (max \(max) characters)."
        case .notFound: "This item no longer exists."
        case .unknown(let message): message
        }
    }
}
