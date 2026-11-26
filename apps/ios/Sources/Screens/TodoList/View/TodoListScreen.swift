import SwiftUI

struct TodoListScreen: View {
    @Bindable var viewModel: TodoListScreenViewModel

    var body: some View {
        List {
            Section {
                HStack {
                    TextField("What needs to be done?", text: $viewModel.state.newTitle)
                        .onSubmit { viewModel.send(.add) }
                        .submitLabel(.done)
                    Button("Add") { viewModel.send(.add) }
                        .disabled(viewModel.state.newTitle.isEmpty)
                }
                if let error = viewModel.state.errorMessage {
                    Text(error).font(.footnote).foregroundStyle(.red)
                }
            }

            Section {
                if viewModel.state.items.isEmpty {
                    ContentUnavailableView("Nothing to do", systemImage: "checkmark.circle")
                }
                ForEach(viewModel.state.items) { item in
                    Button { viewModel.send(.toggle(id: item.id)) } label: {
                        Label {
                            Text(item.title)
                                .strikethrough(item.done)
                                .foregroundStyle(item.done ? .secondary : .primary)
                        } icon: {
                            Image(systemName: item.done ? "checkmark.circle.fill" : "circle")
                        }
                    }
                    .swipeActions {
                        Button("Delete", role: .destructive) { viewModel.send(.remove(id: item.id)) }
                    }
                }
            } footer: {
                Text("\(viewModel.state.remainingCount) remaining")
            }
        }
        .navigationTitle("Todos")
        .toolbar {
            ToolbarItem(placement: .topBarLeading) {
                Button("Clear completed") { viewModel.send(.clearCompleted) }
            }
            ToolbarItem(placement: .topBarTrailing) {
                if viewModel.state.isImporting {
                    ProgressView()
                } else {
                    Button("Import", systemImage: "square.and.arrow.down") { viewModel.send(.importSamples) }
                }
            }
        }
    }
}

#Preview("With items") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock.preview))
    }
}

#Preview("Empty") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock()))
    }
}
