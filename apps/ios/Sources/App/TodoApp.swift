import SwiftUI

@main
struct TodoApp: App {
    // The real Rust-backed service. Previews/tests use `TodoServiceProxyMock` instead.
    private let todoService: TodoServiceProxyProtocol = TodoServiceProxy()

    var body: some Scene {
        WindowGroup {
            NavigationStack {
                TodoListScreen(viewModel: TodoListScreenViewModel(todoService: todoService))
                    .navigationTitle("Việc cần làm")
            }
            .environment(\.locale, Locale(identifier: "vi_VN")) // UI copy is Vietnamese (spec)
        }
    }
}
