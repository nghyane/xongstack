import Testing
@testable import TodoApp
import AppCoreFFI

@MainActor
struct TodoListScreenViewModelTests {
    @Test func addClearsTitleAndAppendsItem() {
        let mock = TodoServiceProxyMock()
        let viewModel = TodoListScreenViewModel(todoService: mock)

        viewModel.state.newTitle = "Buy milk"
        viewModel.send(.add)

        #expect(viewModel.state.newTitle.isEmpty)
        #expect(viewModel.state.items.map(\.title) == ["Buy milk"])
        #expect(viewModel.state.errorMessage == nil)
    }

    @Test func emptyTitleShowsError() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock())
        viewModel.state.newTitle = "   "
        viewModel.send(.add)
        #expect(viewModel.state.errorMessage != nil)
    }

    @Test func filtersAndImportant() {
        let mock = TodoServiceProxyMock.preview
        let viewModel = TodoListScreenViewModel(todoService: mock)
        viewModel.send(.selectFilter(.important))
        #expect(viewModel.state.visibleItems.count == 2)
        viewModel.send(.toggleImportant(id: 2))
        #expect(viewModel.state.visibleItems.count == 1)
        viewModel.send(.selectFilter(.completed))
        #expect(viewModel.state.visibleItems.map(\.id) == [1])
    }

    @Test func removeShowsToastAndUndoRestores() {
        let mock = TodoServiceProxyMock.preview
        let viewModel = TodoListScreenViewModel(todoService: mock)
        let before = viewModel.state.items
        viewModel.send(.remove(id: 3))
        #expect(viewModel.state.toast?.canUndo == true)
        #expect(viewModel.state.toast?.message == "Đã xoá “Hoàn thiện giao diện iOS”")
        #expect(viewModel.state.items.count == before.count - 1)
        viewModel.send(.undo)
        #expect(viewModel.state.items == before)
        #expect(viewModel.state.toast == nil)
    }

    @Test func completedItemsAreGroupedAfterSettling() async throws {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.toggle(id: 3))
        #expect(viewModel.state.openItems.contains { $0.id == 3 }) // still settling in place
        try await Task.sleep(for: TodoListScreenViewModel.settleDelay + .milliseconds(300))
        #expect(viewModel.state.completedItems.map(\.id).contains(3))
    }

    // MARK: - Saving fails

    @Test func aFailedSaveSaysSoAndChangesNothing() {
        let mock = TodoServiceProxyMock.preview
        let viewModel = TodoListScreenViewModel(todoService: mock)
        let before = viewModel.state.items
        mock.failSaves = true
        for action: TodoListScreenViewAction in [.toggle(id: 3), .toggleImportant(id: 3), .remove(id: 3), .clearCompleted] {
            viewModel.state.toast = nil
            viewModel.send(action)
            #expect(viewModel.state.toast?.message == TodoListScreenViewModel.storageError)
            #expect(viewModel.state.toast?.problem == true)
            #expect(viewModel.state.toast?.canUndo == false)
        }
        #expect(viewModel.state.items == before)
    }

    @Test func aFailedUndoKeepsUndoOnScreen() {
        let mock = TodoServiceProxyMock.preview
        let viewModel = TodoListScreenViewModel(todoService: mock)
        viewModel.send(.remove(id: 3))
        mock.failSaves = true
        viewModel.send(.undo)
        #expect(viewModel.state.toast?.canUndo == true)
        #expect(viewModel.state.toast?.problem == true)
        mock.failSaves = false
        viewModel.send(.undo)
        #expect(viewModel.state.items.contains { $0.id == 3 })
        #expect(viewModel.state.toast == nil)
    }

    @Test func aFileThatCouldNotBeOpenedIsSaidOnceAndStays() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock(openFailed: true))
        #expect(viewModel.state.toast?.message == TodoListScreenViewModel.openError)
        #expect(viewModel.state.toast?.sticky == true)
        #expect(TodoListScreenViewModel(todoService: TodoServiceProxyMock()).state.toast == nil)
    }

    @Test func typingClearsError() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock())
        viewModel.send(.add)
        #expect(viewModel.state.errorMessage != nil)
        viewModel.titleChanged()
        #expect(viewModel.state.errorMessage == nil)
    }

    @Test func headerSubtitleAndProgress() {
        let empty = TodoListScreenViewModel(todoService: TodoServiceProxyMock())
        #expect(empty.state.subtitle == "Chưa có việc nào")
        #expect(empty.state.progress == nil) // no pie for an empty list

        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        #expect(viewModel.state.subtitle == "Còn 3 việc · xong 1")
        #expect(viewModel.state.progress == 0.25)
        viewModel.send(.remove(id: 1))
        #expect(viewModel.state.subtitle == "Còn 3 việc")
    }

    @Test func celebratesOnlyWhenEverythingIsDone() {
        let mock = TodoServiceProxyMock(items: [.init(id: 1, title: "a", done: false, important: false)])
        let viewModel = TodoListScreenViewModel(todoService: mock)
        viewModel.send(.selectFilter(.active))
        #expect(!viewModel.state.celebrates) // open work left
        viewModel.send(.toggle(id: 1))
        #expect(viewModel.state.visibleItems.isEmpty)
        #expect(viewModel.state.celebrates)
        #expect(viewModel.state.subtitle == "Xong cả 1 việc")

        let empty = TodoListScreenViewModel(todoService: TodoServiceProxyMock())
        empty.send(.selectFilter(.active))
        #expect(!empty.state.celebrates) // nothing was ever done
    }

    // MARK: - Rename

    @Test func renameSavesTrimmedTitleAndEndsEditing() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.beginRename(id: 3))
        #expect(viewModel.state.editingID == 3)
        #expect(viewModel.state.editingTitle == "Hoàn thiện giao diện iOS")

        viewModel.state.editingTitle = "  Giao diện mới  "
        viewModel.send(.commitRename)
        #expect(viewModel.state.editingID == nil)
        #expect(viewModel.state.editError == nil)
        #expect(title(of: 3, in: viewModel) == "Giao diện mới")
    }

    @Test func invalidRenameShowsErrorUntilTheTitleChanges() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.beginRename(id: 3))
        viewModel.state.editingTitle = "   "
        viewModel.send(.commitRename)
        #expect(viewModel.state.editingID == 3)
        #expect(viewModel.state.editError == "Hãy nhập nội dung công việc.")

        // Return dismissed the keyboard: the blur must not hide the error just shown.
        viewModel.send(.endRename(id: 3))
        #expect(viewModel.state.editingID == 3)

        viewModel.editingTitleChanged()
        #expect(viewModel.state.editError == nil)
        #expect(title(of: 3, in: viewModel) == "Hoàn thiện giao diện iOS")
    }

    @Test func tappingAwayFromARejectedTitleDropsIt() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.beginRename(id: 3))
        viewModel.state.editingTitle = "   "
        viewModel.send(.commitRename)
        viewModel.send(.endRename(id: 3)) // the blur caused by Return: ignored
        #expect(viewModel.state.editingID == 3)
        viewModel.send(.endRename(id: 3)) // a real blur later: the invalid draft goes
        #expect(viewModel.state.editingID == nil)
        #expect(title(of: 3, in: viewModel) == "Hoàn thiện giao diện iOS")
    }

    @Test func leavingTheFieldKeepsValidEditsAndDropsInvalidOnes() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.beginRename(id: 2))
        viewModel.state.editingTitle = "Viết Rust core"
        viewModel.send(.endRename(id: 2))
        #expect(viewModel.state.editingID == nil)
        #expect(title(of: 2, in: viewModel) == "Viết Rust core")

        viewModel.send(.beginRename(id: 2))
        viewModel.state.editingTitle = ""
        viewModel.send(.endRename(id: 2))
        #expect(viewModel.state.editingID == nil)
        #expect(title(of: 2, in: viewModel) == "Viết Rust core")
    }

    @Test func blurOfAnOldFieldDoesNotCloseTheNewOne() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.beginRename(id: 2))
        viewModel.state.editingTitle = "Viết Rust core"
        viewModel.send(.beginRename(id: 3)) // saves row 2 first
        #expect(title(of: 2, in: viewModel) == "Viết Rust core")
        viewModel.send(.endRename(id: 2))
        #expect(viewModel.state.editingID == 3)
    }

    @Test func cancelRenameKeepsTheOldTitle() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.beginRename(id: 3))
        viewModel.state.editingTitle = "Khác"
        viewModel.send(.cancelRename)
        #expect(viewModel.state.editingID == nil)
        #expect(title(of: 3, in: viewModel) == "Hoàn thiện giao diện iOS")
    }

    @Test func filterChangeOrDeletionStopsEditing() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.beginRename(id: 3))
        viewModel.send(.selectFilter(.important))
        #expect(viewModel.state.editingID == nil)

        viewModel.send(.selectFilter(.all))
        viewModel.send(.beginRename(id: 3))
        viewModel.send(.remove(id: 3))
        #expect(viewModel.state.editingID == nil)
    }

    private func title(of id: UInt64, in viewModel: TodoListScreenViewModel) -> String? {
        viewModel.state.items.first(where: { $0.id == id })?.title
    }

    @Test func diffsAreAppliedInOrder() {
        var items: [TodoItem] = []
        items.apply(.reset(values: [.init(id: 1, title: "a", done: false, important: false)]))
        items.apply(.pushBack(value: .init(id: 2, title: "b", done: false, important: false)))
        items.apply(.set(index: 0, value: .init(id: 1, title: "a", done: true, important: false)))
        items.apply(.remove(index: 1))
        #expect(items == [.init(id: 1, title: "a", done: true, important: false)])
    }
}
