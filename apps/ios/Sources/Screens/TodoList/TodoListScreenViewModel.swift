import Combine
import Foundation
import Observation
import AppCoreFFI

/// One-way data flow: View --send(action)--> ViewModel --calls--> Proxy (Rust)
///                    View <--state-------- ViewModel <--itemsPublisher--
@Observable
final class TodoListScreenViewModel {
    var state = TodoListScreenViewState()

    @ObservationIgnored private let todoService: TodoServiceProxyProtocol
    @ObservationIgnored private var cancellables = Set<AnyCancellable>()
    @ObservationIgnored private var toastTask: Task<Void, Never>?
    /// Return on an invalid rename also ends focus; that blur must not drop the draft.
    @ObservationIgnored private var ignoreNextBlur = false

    static let storageError = "Chưa lưu được thay đổi. Thử lại nhé."
    static let openError = "Không mở được dữ liệu đã lưu. Lần này chưa lưu thay đổi."

    /// How long a just-completed row stays in place before moving to "Đã xong".
    static let settleDelay: Duration = .milliseconds(Int(DS.Motion.slow * 2000))
    static let toastDuration: Duration = .seconds(5)

    init(todoService: TodoServiceProxyProtocol) {
        self.todoService = todoService
        todoService.itemsPublisher
            .sink { [weak self] items in self?.itemsChanged(items) }
            .store(in: &cancellables)
        if todoService.openFailed {
            showToast(Self.openError, canUndo: false, problem: true, sticky: true)
        }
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
            guard filter != state.filter else { return }
            state.filter = filter
            endEditing()
        case .toggle(let id):
            switch todoService.toggle(id: id) {
            case .success(let item): if item.done, state.filter.groupsCompleted { settle(id) }
            case .failure(let error): failed(error)
            }
        case .toggleImportant(let id):
            if case .failure(let error) = todoService.toggleImportant(id: id) { failed(error) }
        case .remove(let id):
            let title = state.items.first { $0.id == id }?.title ?? ""
            switch todoService.remove(id: id) {
            case .success: showToast("Đã xoá “\(Self.ellipsize(title, max: 32))”", canUndo: true)
            case .failure(let error): failed(error)
            }
        case .clearCompleted:
            switch todoService.clearCompleted() {
            case .success(let count): if count > 0 { showToast("Đã xoá \(count) việc đã xong", canUndo: true) }
            case .failure(let error): failed(error)
            }
        case .undo:
            switch todoService.undoLastRemoval() {
            case .success: state.toast = nil
            // Keep Undo on screen so it can be tried again.
            case .failure(let error): showToast(Self.message(for: error), canUndo: true, problem: true)
            }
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
        case .beginRename(let id):
            guard state.editingID != id, let item = state.items.first(where: { $0.id == id }) else { return }
            if state.editingID != nil { finishEditing() } // another row was open: same rule as blur
            state.editingID = id
            state.editingTitle = item.title
            state.editError = nil
        case .commitRename:
            guard let id = state.editingID else { return }
            switch todoService.rename(id: id, title: state.editingTitle) {
            case .success:
                endEditing()
            case .failure(.storage):
                failed(.storage)
            case .failure(let error):
                state.editError = Self.message(for: error)
                ignoreNextBlur = true
            }
        case .cancelRename:
            endEditing()
        case .endRename(let id):
            guard state.editingID == id else { return }
            if ignoreNextBlur {
                ignoreNextBlur = false
                return
            }
            finishEditing() // spec: leaving the field keeps a valid edit, drops an invalid one
        }
    }

    /// Clears a stale validation error as soon as the user edits the title.
    func titleChanged() {
        if state.errorMessage != nil { state.errorMessage = nil }
    }

    /// Same for the inline rename field.
    func editingTitleChanged() {
        if state.editError != nil { state.editError = nil }
        ignoreNextBlur = false
    }

    private func itemsChanged(_ items: [TodoItem]) {
        state.items = items
        // The row being renamed is gone (deleted, cleared): stop editing it.
        if let id = state.editingID, !items.contains(where: { $0.id == id }) { endEditing() }
    }

    /// Saves the draft if the core accepts it, otherwise drops it; editing ends either way.
    /// Only a failed save is reported (an invalid draft is dropped on purpose).
    private func finishEditing() {
        if let id = state.editingID, case .failure(.storage) = todoService.rename(id: id, title: state.editingTitle) {
            failed(.storage)
        }
        endEditing()
    }

    /// A change was not made: say why, in words a person reads.
    private func failed(_ error: TodoServiceProxyError) {
        showToast(Self.message(for: error), canUndo: false, problem: true)
    }

    private func endEditing() {
        ignoreNextBlur = false
        state.editingID = nil
        state.editingTitle = ""
        state.editError = nil
    }

    private func settle(_ id: UInt64) {
        state.settling.insert(id)
        Task {
            try? await Task.sleep(for: Self.settleDelay)
            state.settling.remove(id)
        }
    }

    private func showToast(_ message: String, canUndo: Bool, problem: Bool = false, sticky: Bool = false) {
        let toast = TodoToast(message: message, canUndo: canUndo, problem: problem, sticky: sticky)
        state.toast = toast
        toastTask?.cancel()
        guard !sticky else { return }
        toastTask = Task {
            try? await Task.sleep(for: Self.toastDuration)
            guard !Task.isCancelled, state.toast?.id == toast.id else { return }
            state.toast = nil
        }
    }

    private static func ellipsize(_ text: String, max: Int) -> String {
        text.count <= max ? text : String(text.prefix(max - 1)) + "…"
    }

    private static func message(for error: TodoServiceProxyError) -> String {
        switch error {
        case .emptyTitle: "Hãy nhập nội dung công việc."
        case .titleTooLong(let max): "Nội dung quá dài (tối đa \(max) ký tự)."
        case .notFound: "Công việc này không còn tồn tại."
        case .storage: storageError
        case .unknown: "Đã có lỗi xảy ra." // the technical text goes to logs, not to people
        }
    }
}
