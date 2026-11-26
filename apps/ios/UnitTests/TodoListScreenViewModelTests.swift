import Testing
@testable import TodoApp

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
        #expect(viewModel.state.items.count == before.count - 1)
        viewModel.send(.undo)
        #expect(viewModel.state.items == before)
        #expect(viewModel.state.toast == nil)
    }

    @Test func completedItemsAreGroupedAfterSettling() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock.preview)
        viewModel.send(.toggle(id: 3))
        #expect(viewModel.state.openItems.contains { $0.id == 3 }) // still settling in place
        viewModel.state.settling.removeAll()
        #expect(viewModel.state.completedItems.map(\.id).contains(3))
    }

    @Test func typingClearsError() {
        let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock())
        viewModel.send(.add)
        #expect(viewModel.state.errorMessage != nil)
        viewModel.titleChanged()
        #expect(viewModel.state.errorMessage == nil)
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
