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
                if state.filter == .completed || state.filter == .important { state.filter = .all }
            case .failure(let error):
                state.errorMessage = Self.message(for: error)
            }
        case .selectFilter(let filter):
            state.filter = filter
        case .toggle(let id):
            _ = todoService.toggle(id: id)
        case .toggleImportant(let id):
            _ = todoService.toggleImportant(id: id)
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
        case .emptyTitle: "Hãy nhập nội dung công việc."
        case .titleTooLong(let max): "Nội dung quá dài (tối đa \(max) ký tự)."
        case .notFound: "Công việc này không còn tồn tại."
        case .unknown(let message): message
        }
    }
}
