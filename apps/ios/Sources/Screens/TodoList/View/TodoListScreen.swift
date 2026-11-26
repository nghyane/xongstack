import SwiftUI

/// Spec: spec/screens/todo-list.md · Tokens: DS (design/tokens.json)
struct TodoListScreen: View {
    @Bindable var viewModel: TodoListScreenViewModel
    @FocusState private var composerFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var state: TodoListScreenViewState { viewModel.state }

    var body: some View {
        List {
            Section {
                header
                filterBar
                composer
            }
            .listRowBackground(Color.clear)
            .listRowSeparator(.hidden)
            .listRowInsets(EdgeInsets(top: 6, leading: 16, bottom: 6, trailing: 16))

            Section {
                if state.visibleItems.isEmpty {
                    emptyState
                } else {
                    ForEach(state.openItems) { item in
                        TodoRow(item: item) { viewModel.send($0) }
                    }
                }
            } footer: {
                if state.completedItems.isEmpty { footer }
            }
            .listRowBackground(DS.Colors.surface)
            .listRowSeparatorTint(DS.Colors.border)

            if !state.completedItems.isEmpty {
                Section {
                    if state.showCompleted {
                        ForEach(state.completedItems) { item in
                            TodoRow(item: item) { viewModel.send($0) }
                        }
                    }
                } header: {
                    Button { viewModel.send(.toggleCompletedGroup) } label: {
                        HStack(spacing: 6) {
                            Image(systemName: "chevron.right")
                                .rotationEffect(.degrees(state.showCompleted ? 90 : 0))
                            Text("Đã xong · \(state.completedItems.count)")
                        }
                        .font(DS.Typography.overline)
                        .foregroundStyle(DS.Colors.textTertiary)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(state.showCompleted ? "Thu gọn việc đã xong" : "Mở rộng việc đã xong")
                } footer: {
                    footer
                }
                .listRowBackground(DS.Colors.surface)
                .listRowSeparatorTint(DS.Colors.border)
            }
        }
        .listStyle(.insetGrouped)
        .scrollContentBackground(.hidden)
        .background(DS.Colors.background)
        .toolbarBackground(DS.Colors.background, for: .navigationBar)
        .toolbar(.hidden, for: .navigationBar) // the screen has its own large title
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.visibleItems)
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.settling)
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.toast)
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.showCompleted)
        .tint(DS.Colors.accent)
        .overlay(alignment: .bottom) { toastView }
    }

    // MARK: - Header

    private var header: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(Date.now, format: .dateTime.weekday(.wide).day().month(.wide))
                .font(DS.Typography.overline)
                .textCase(.uppercase)
                .foregroundStyle(DS.Colors.textTertiary)
            Text(state.filter.title)
                .font(DS.Typography.display)
                .foregroundStyle(DS.Colors.textPrimary)
            HStack {
                Text("\(state.remainingCount) việc còn lại · \(state.doneCount) đã xong")
                    .font(.subheadline)
                    .foregroundStyle(DS.Colors.textSecondary)
                Spacer()
                Text(state.progress, format: .percent.precision(.fractionLength(0)))
                    .font(DS.Typography.callout.weight(.semibold))
                    .foregroundStyle(DS.Colors.textPrimary)
                    .contentTransition(.numericText())
            }
            ProgressView(value: state.progress)
                .tint(DS.Colors.accent)
                .padding(.top, 4)
                // Spec: progress tweens (slow), but never animates under Reduce Motion.
                .animation(reduceMotion ? nil : .easeInOut(duration: DS.Motion.slow), value: state.progress)
        }
        .padding(.top, 8)
    }

    // MARK: - Filters

    private var filterBar: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(TodoFilter.allCases, id: \.self) { filter in
                    let selected = filter == state.filter
                    Button { viewModel.send(.selectFilter(filter)) } label: {
                        HStack(spacing: 6) {
                            Image(systemName: filter.systemImage)
                            Text(filter.title)
                            Text("\(state.count(filter))")
                                .foregroundStyle(selected ? DS.Colors.accent : DS.Colors.textTertiary)
                        }
                        .font(DS.Typography.callout)
                        .padding(.horizontal, 12)
                        .frame(height: 34)
                        .foregroundStyle(selected ? DS.Colors.accent : DS.Colors.textSecondary)
                        .background(selected ? DS.Colors.accentSoft : DS.Colors.surface, in: Capsule())
                        .overlay(Capsule().stroke(selected ? .clear : DS.Colors.border))
                    }
                    .buttonStyle(.plain)
                }
            }
        }
    }

    // MARK: - Composer

    private var composer: some View {
        VStack(alignment: .leading, spacing: 6) {
            DSCard {
                HStack(spacing: 12) {
                    Image(systemName: "plus")
                        .font(.body.weight(.semibold))
                        .foregroundStyle(DS.Colors.accent)
                    TextField("Thêm một việc cần làm…", text: $viewModel.state.newTitle)
                        .font(DS.Typography.body)
                        .onChange(of: viewModel.state.newTitle) { viewModel.titleChanged() }
                        .focused($composerFocused)
                        .submitLabel(.done)
                        .onSubmit { viewModel.send(.add) }
                    Button { viewModel.send(.add) } label: {
                        Text("Thêm")
                            .font(DS.Typography.callout)
                            .padding(.horizontal, 14)
                            .frame(height: 34)
                            .background(DS.Colors.accentSolid, in: RoundedRectangle(cornerRadius: DS.Radius.md))
                            .foregroundStyle(DS.Colors.onAccent)
                    }
                    .buttonStyle(.plain)
                    .disabled(state.newTitle.trimmingCharacters(in: .whitespaces).isEmpty)
                }
                .padding(.leading, 16)
                .padding(.trailing, 8)
                .frame(height: 54)
            }
            .overlay(
                RoundedRectangle(cornerRadius: DS.Radius.lg)
                    .stroke(composerBorder, lineWidth: composerFocused || state.errorMessage != nil ? 1.5 : 0)
            )
            .shadow(color: composerFocused ? DS.Colors.accent.opacity(0.18) : .clear, radius: 0, x: 0, y: 0)
            .animation(.easeOut(duration: DS.Motion.fast), value: composerFocused)
            if let error = state.errorMessage {
                Text(error).font(DS.Typography.caption).foregroundStyle(DS.Colors.danger).padding(.leading, 4)
            }
        }
    }

    private var composerBorder: Color {
        if state.errorMessage != nil { return DS.Colors.danger }
        return composerFocused ? DS.Colors.accent : .clear
    }

    // MARK: - Toast

    @ViewBuilder
    private var toastView: some View {
        if let toast = state.toast {
            HStack(spacing: 16) {
                Text(toast.message).lineLimit(1)
                if toast.canUndo {
                    Button {
                        viewModel.send(.undo)
                    } label: {
                        Label("Hoàn tác", systemImage: "arrow.uturn.backward")
                            .foregroundStyle(DS.Colors.accentInverse)
                    }
                    .buttonStyle(.plain)
                }
            }
            .font(DS.Typography.callout)
            .foregroundStyle(DS.Colors.surface)
            .padding(.horizontal, 16)
            .padding(.vertical, 12)
            .background(DS.Colors.textPrimary, in: RoundedRectangle(cornerRadius: DS.Radius.md))
            .shadow(color: .black.opacity(0.15), radius: 12, y: 4)
            .padding(.bottom, 16)
            .id(toast.id)
            .transition(reduceMotion ? .opacity : .move(edge: .bottom).combined(with: .opacity))
            .onTapGesture { viewModel.send(.dismissToast) }
            .accessibilityAddTraits(.isStaticText)
        }
    }

    // MARK: - Empty state & footer

    private var emptyState: some View {
        let (title, message, symbol) = state.filter.emptyState
        return VStack(spacing: 10) {
            Image(systemName: symbol)
                .font(.title3)
                .foregroundStyle(DS.Colors.accent)
                .frame(width: 48, height: 48)
                .background(DS.Colors.accentSoft, in: Circle())
            Text(title).font(DS.Typography.title).foregroundStyle(DS.Colors.textPrimary)
            Text(message).font(.subheadline).foregroundStyle(DS.Colors.textSecondary)
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 40)
    }

    private var footer: some View {
        HStack {
            Text("\(state.visibleItems.count) công việc")
            Spacer()
            if state.isImporting {
                ProgressView().controlSize(.small)
            } else {
                #if DEBUG
                Button("Thêm việc mẫu") { viewModel.send(.importSamples) } // developer affordance
                #endif
            }
            if state.doneCount > 0 {
                Button("Xoá việc đã xong", role: .destructive) { viewModel.send(.clearCompleted) }
                    .padding(.leading, 8)
            }
        }
        .font(DS.Typography.caption)
        .foregroundStyle(DS.Colors.textTertiary)
        .padding(.top, 4)
    }
}

// MARK: - Row

private struct TodoRow: View {
    let item: TodoItem
    let send: (TodoListScreenViewAction) -> Void

    var body: some View {
        HStack(spacing: 12) {
            Button { send(.toggle(id: item.id)) } label: { DSCheckbox(isOn: item.done) }
                .buttonStyle(.plain)
                .sensoryFeedback(.success, trigger: item.done) { _, done in done }
                .accessibilityLabel(item.done ? "Đánh dấu chưa xong" : "Đánh dấu đã xong")

            Text(item.title)
                .font(DS.Typography.body)
                .strikethrough(item.done, color: DS.Colors.textTertiary)
                .foregroundStyle(item.done ? DS.Colors.textTertiary : DS.Colors.textPrimary)
                .lineLimit(2)
                .frame(maxWidth: .infinity, alignment: .leading)

            Button { send(.toggleImportant(id: item.id)) } label: {
                Image(systemName: item.important ? "star.fill" : "star")
                    .foregroundStyle(item.important ? DS.Colors.star : DS.Colors.textTertiary)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(item.important ? "Bỏ gắn sao" : "Gắn sao")
        }
        .frame(minHeight: 44)
        .swipeActions(edge: .trailing) {
            Button("Xoá", systemImage: "trash", role: .destructive) { send(.remove(id: item.id)) }
        }
        .swipeActions(edge: .leading) {
            Button(item.done ? "Chưa xong" : "Xong", systemImage: "checkmark") { send(.toggle(id: item.id)) }
                .tint(DS.Colors.success)
        }
    }
}

#Preview("Có dữ liệu") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock.preview))
    }
}

#Preview("Trống · Tối") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock()))
    }
    .preferredColorScheme(.dark)
}
