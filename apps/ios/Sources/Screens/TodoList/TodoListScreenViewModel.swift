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
    @ObservationIgnored private var toastTask: Task<Void, Never>?

    /// How long a just-completed row stays in place before moving to "Đã xong".
    static let settleDelay: Duration = .milliseconds(Int(DS.Motion.slow * 2000))
    static let toastDuration: Duration = .seconds(5)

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
            case .success(let item):
                state.newTitle = ""
                state.errorMessage = nil
                if !state.filter.matches(item) { state.filter = .all }
            case .failure(let error):
                state.errorMessage = Self.message(for: error)
            }
        case .selectFilter(let filter):
            state.filter = filter
        case .toggle(let id):
            guard case .success(let item) = todoService.toggle(id: id) else { return }
            if item.done, state.filter.groupsCompleted { settle(id) }
        case .toggleImportant(let id):
            _ = todoService.toggleImportant(id: id)
        case .remove(let id):
            let title = state.items.first { $0.id == id }?.title ?? ""
            if case .success = todoService.remove(id: id) {
                showToast("Đã xoá “\(title)”", canUndo: true)
            }
        case .clearCompleted:
            let count = todoService.clearCompleted()
            if count > 0 { showToast("Đã xoá \(count) việc đã xong", canUndo: true) }
        case .undo:
            todoService.undoLastRemoval()
            state.toast = nil
        case .dismissToast:
            state.toast = nil
        case .toggleCompletedGroup:
            state.showCompleted.toggle()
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

    /// Clears a stale validation error as soon as the user edits the title.
    func titleChanged() {
        if state.errorMessage != nil { state.errorMessage = nil }
    }

    private func settle(_ id: UInt64) {
        state.settling.insert(id)
        Task {
            try? await Task.sleep(for: Self.settleDelay)
            state.settling.remove(id)
        }
    }

    private func showToast(_ message: String, canUndo: Bool) {
        let toast = TodoToast(message: message, canUndo: canUndo)
        state.toast = toast
        toastTask?.cancel()
        toastTask = Task {
            try? await Task.sleep(for: Self.toastDuration)
            guard !Task.isCancelled, state.toast?.id == toast.id else { return }
            state.toast = nil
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
