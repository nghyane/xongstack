import SwiftUI

/// Behaviour: spec/screens/todo-list.md · Style: docs/DESIGN.md (Mobile column) via `DS`.
/// Same structure and copy as the desktop reference (apps/desktop/src/todo/view.rs):
/// large title + "◔ subtitle", filter chips, plain list on `surface`, collapsible
/// "Đã xong" group, floating composer pill at the bottom, toast above it.
struct TodoListScreen: View {
    @Bindable var viewModel: TodoListScreenViewModel
    @FocusState private var composerFocused: Bool
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var state: TodoListScreenViewState { viewModel.state }

    var body: some View {
        List {
            summary
            filterBar
            if state.visibleItems.isEmpty {
                emptyState
            } else {
                ForEach(state.openItems) { item in row(item) }
                if !state.completedItems.isEmpty {
                    completedHeader
                    if state.showCompleted {
                        ForEach(state.completedItems) { item in row(item) }
                    }
                }
            }
        }
        .listStyle(.plain)
        .scrollContentBackground(.hidden)
        .background(DS.Colors.surface)
        .environment(\.defaultMinListRowHeight, 0)
        .scrollDismissesKeyboard(.interactively)
        .navigationTitle(state.filter.title)
        .navigationBarTitleDisplayMode(.large)
        .toolbarBackground(DS.Colors.surface, for: .navigationBar)
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) { moreMenu }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) { bottomBar }
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.visibleItems)
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.settling)
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.showCompleted)
        .animation(DS.Motion.standard(reduceMotion: reduceMotion), value: state.editingID)
    }

    // MARK: - Header

    /// "◔ Còn 2 việc · xong 1" (desktop `PageHeader` meta). No pie for an empty list.
    private var summary: some View {
        HStack(spacing: DS.Layout.stack) {
            if let progress = state.progress {
                DSProgressRing(value: progress)
            }
            Text(state.subtitle)
                .font(DS.Typography.callout)
                .foregroundStyle(DS.Colors.textSecondary)
            Spacer(minLength: 0)
        }
        .listRowInsets(EdgeInsets(top: 0, leading: DS.Layout.screenPad, bottom: DS.Layout.tight, trailing: DS.Layout.screenPad))
        .listRowSeparator(.hidden)
        .listRowBackground(DS.Colors.surface)
    }

    private var filterBar: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: DS.Layout.tight) {
                ForEach(TodoFilter.allCases, id: \.self) { filter in
                    let isSelected = filter == state.filter
                    Button { viewModel.send(.selectFilter(filter)) } label: {
                        DSChip(title: filter.title, systemImage: filter.systemImage, count: state.count(filter), isSelected: isSelected)
                    }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(isSelected ? [.isSelected] : [])
                }
            }
            // Chip content (not the chip fill) starts on the screen keyline.
            .padding(.horizontal, DS.Layout.screenPad - DS.Layout.gap)
        }
        .listRowInsets(EdgeInsets(top: 0, leading: 0, bottom: DS.Layout.stack, trailing: 0))
        .listRowSeparator(.hidden)
        .listRowBackground(DS.Colors.surface)
    }

    private var moreMenu: some View {
        Menu {
            Button(role: .destructive) { viewModel.send(.clearCompleted) } label: {
                Label("Xoá mọi việc đã xong", systemImage: "trash")
            }
            .disabled(state.doneCount == 0)
            #if DEBUG
            Button { viewModel.send(.importSamples) } label: {
                Label("Thêm việc mẫu", systemImage: "sparkles") // developer affordance
            }
            .disabled(state.isImporting)
            #endif
        } label: {
            Label("Tuỳ chọn", systemImage: "ellipsis.circle")
        }
    }

    // MARK: - List content

    private func row(_ item: TodoItem) -> some View {
        let isEditing = state.editingID == item.id
        return TodoRow(
            item: item,
            isEditing: isEditing,
            editingTitle: $viewModel.state.editingTitle,
            editError: isEditing ? state.editError : nil,
            onEditingTitleChange: { viewModel.editingTitleChanged() },
            send: { viewModel.send($0) }
        )
        // Checkbox glyph on the screen keyline; its 44pt hit area reaches into the inset.
        .listRowInsets(EdgeInsets(
            top: 0,
            leading: DS.Layout.screenPad - DS.Layout.touchSlack,
            bottom: 0,
            trailing: DS.Layout.screenPad - DS.Layout.touchSlack
        ))
        .listRowSeparator(.hidden)
        .listRowBackground(DS.Colors.surface)
    }

    /// "Đã xong  n", collapsible, with "Xoá hết" on the right (desktop `GroupHeader`).
    private var completedHeader: some View {
        let count = state.completedItems.count
        return HStack(spacing: 0) {
            Button { viewModel.send(.toggleCompletedGroup) } label: {
                HStack(spacing: DS.Layout.gap) {
                    Image(systemName: state.showCompleted ? "chevron.down" : "chevron.right")
                        .font(DS.Typography.captionStrong)
                        .foregroundStyle(DS.Colors.icon)
                        .frame(width: DS.Layout.mobileLeading)
                    HStack(spacing: DS.Layout.stack) {
                        Text("Đã xong")
                            .font(DS.Typography.captionStrong)
                            .foregroundStyle(DS.Colors.textSecondary)
                        Text("\(count)")
                            .font(DS.Typography.caption)
                            .foregroundStyle(DS.Colors.textTertiary)
                    }
                    Spacer(minLength: 0)
                }
                .frame(minHeight: DS.Layout.touchTarget)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Đã xong, \(count) việc")
            .accessibilityValue(state.showCompleted ? "Đang mở" : "Đã thu gọn")

            Button("Xoá hết") { viewModel.send(.clearCompleted) }
                .buttonStyle(DSGhostButtonStyle())
                .accessibilityLabel("Xoá mọi việc đã xong")
        }
        .padding(.top, DS.Layout.stack)
        .listRowInsets(EdgeInsets(
            top: 0,
            leading: DS.Layout.screenPad,
            bottom: 0,
            trailing: DS.Layout.screenPad - DS.Layout.stack
        ))
        .listRowSeparator(.hidden)
        .listRowBackground(DS.Colors.surface)
    }

    /// The composer is always in reach right below, so (like desktop) no button here.
    /// "Đang làm" with work done celebrates with the lime brand mark.
    private var emptyState: some View {
        let (title, message, symbol) = state.filter.emptyState
        return DSEmptyState(
            systemImage: symbol,
            celebrate: state.celebrates,
            title: title,
            message: message
        )
        .listRowInsets(EdgeInsets(top: 0, leading: DS.Layout.screenPad, bottom: 0, trailing: DS.Layout.screenPad))
        .listRowSeparator(.hidden)
        .listRowBackground(DS.Colors.surface)
    }

    // MARK: - Bottom: toast, composer error, composer

    private var bottomBar: some View {
        VStack(spacing: DS.Layout.stack) {
            if let toast = state.toast {
                DSToast(
                    message: toast.message,
                    systemImage: "trash",
                    actionTitle: toast.canUndo ? "Hoàn tác" : nil,
                    action: { viewModel.send(.undo) }
                )
                .id(toast.id)
                .transition(arrivalTransition(travel: 12))
                .onTapGesture { viewModel.send(.dismissToast) }
            }
            if let error = state.errorMessage {
                Text(error)
                    .font(DS.Typography.caption)
                    .foregroundStyle(DS.Colors.danger)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.leading, DS.Layout.textKeyline - DS.Layout.screenPad) // on the field text
                    .transition(.opacity)
            }
            composer
        }
        .padding(.horizontal, DS.Layout.screenPad)
        .padding(.top, DS.Layout.stack)
        .padding(.bottom, DS.Layout.stack)
        .animation(DS.Motion.decelerate(reduceMotion: reduceMotion), value: state.toast)
        .animation(DS.Motion.decelerate(reduceMotion: reduceMotion), value: state.errorMessage)
    }

    /// Floating pill: `raised` + border + soft shadow; focus → `control` stroke, error →
    /// `danger`. The round send button appears only when there is something to add.
    /// Its text starts on the row text keyline (pad + icon + stack = textKeyline − screenPad).
    private var composer: some View {
        HStack(spacing: DS.Layout.stack) {
            Image(systemName: "plus")
                .font(DS.Typography.body.weight(.medium))
                .foregroundStyle(DS.Colors.icon)
                .frame(width: DS.Layout.icon)
                .accessibilityHidden(true)
            TextField("Việc gì tiếp theo?", text: $viewModel.state.newTitle)
                .font(DS.Typography.body)
                .foregroundStyle(DS.Colors.text)
                .focused($composerFocused)
                .submitLabel(.done)
                .onSubmit {
                    viewModel.send(.add)
                    composerFocused = true // like desktop: keep typing the next task
                }
                .onChange(of: viewModel.state.newTitle) { viewModel.titleChanged() }
            if !isComposerEmpty {
                Button { viewModel.send(.add) } label: {
                    Image(systemName: "arrow.up")
                        .font(DS.Typography.body.weight(.semibold))
                }
                .buttonStyle(DSRoundButtonStyle())
                .accessibilityLabel("Thêm")
                .transition(popTransition)
            }
        }
        .padding(.leading, DS.Layout.textKeyline - DS.Layout.screenPad - DS.Layout.icon - DS.Layout.stack)
        // With the button: its 32pt circle sits concentric in the pill (44pt hit area).
        .padding(.trailing, isComposerEmpty ? DS.Layout.screenPad : DS.Layout.tight)
        .frame(minHeight: DS.Layout.composer)
        .dsOverlaySurface(in: Capsule(), stroke: composerStroke)
        .animation(DS.Motion.pop(reduceMotion: reduceMotion), value: isComposerEmpty)
        .animation(.easeOut(duration: DS.Motion.fast), value: composerFocused)
    }

    private var isComposerEmpty: Bool {
        state.newTitle.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private var composerStroke: Color? {
        if state.errorMessage != nil { return DS.Colors.danger }
        return composerFocused ? DS.Colors.control : nil
    }

    // MARK: - Transitions (Reduce Motion: fade only)

    private func arrivalTransition(travel: CGFloat) -> AnyTransition {
        reduceMotion ? AnyTransition.opacity : AnyTransition.opacity.combined(with: .offset(y: travel))
    }

    private var popTransition: AnyTransition {
        reduceMotion ? AnyTransition.opacity : AnyTransition.scale(scale: 0.6).combined(with: .opacity)
    }
}

// MARK: - Row

/// Checkbox · title (tap = rename in place) · filled star when important.
/// Swipe right = star, swipe left = delete (undo toast), long press = context menu.
private struct TodoRow: View {
    let item: TodoItem
    let isEditing: Bool
    @Binding var editingTitle: String
    let editError: String?
    let onEditingTitleChange: () -> Void
    let send: (TodoListScreenViewAction) -> Void
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: DS.Layout.gap - DS.Layout.touchSlack) {
                checkbox
                if isEditing {
                    RenameField(
                        id: item.id,
                        title: $editingTitle,
                        hasError: editError != nil,
                        onChange: onEditingTitleChange,
                        send: send
                    )
                } else {
                    title
                }
                trailing
            }
            .frame(minHeight: DS.Layout.touchTarget)
            // Editing: lifted like a focused floating field — `raised`, 1pt `control` ring
            // (`danger` on error), soft shadow (desktop `ListRow` editing).
            .background {
                if isEditing {
                    Color.clear.dsOverlaySurface(
                        in: RoundedRectangle(cornerRadius: DS.Radius.md),
                        stroke: editError == nil ? DS.Colors.control : DS.Colors.danger
                    )
                }
            }
            .animation(DS.Motion.pop(reduceMotion: reduceMotion), value: item.important)

            if let editError {
                Text(editError)
                    .font(DS.Typography.caption)
                    .foregroundStyle(DS.Colors.danger)
                    .padding(.leading, DS.Layout.touchTarget + DS.Layout.gap - DS.Layout.touchSlack)
                    .padding(.vertical, DS.Layout.tight)
                    .transition(.opacity)
            }
        }
        .swipeActions(edge: .leading, allowsFullSwipe: true) {
            Button { send(.toggleImportant(id: item.id)) } label: {
                Label(item.important ? "Bỏ gắn sao" : "Gắn sao", systemImage: item.important ? "star.slash" : "star.fill")
            }
            .tint(DS.Colors.starFill) // white label ≥ 3:1 (`star` is for the glyph only)
        }
        .swipeActions(edge: .trailing, allowsFullSwipe: true) {
            Button(role: .destructive) { send(.remove(id: item.id)) } label: {
                Label("Xoá", systemImage: "trash")
            }
            .tint(DS.Colors.dangerFill)
        }
        .contextMenu {
            Button { send(.toggle(id: item.id)) } label: {
                Label(item.done ? "Đánh dấu chưa xong" : "Đánh dấu đã xong", systemImage: item.done ? "circle" : "checkmark.circle")
            }
            Button { send(.toggleImportant(id: item.id)) } label: {
                Label(item.important ? "Bỏ gắn sao" : "Gắn sao", systemImage: item.important ? "star.slash" : "star")
            }
            Button { send(.beginRename(id: item.id)) } label: {
                Label("Sửa tên việc", systemImage: "pencil")
            }
            Divider()
            Button(role: .destructive) { send(.remove(id: item.id)) } label: {
                Label("Xoá việc", systemImage: "trash")
            }
        }
    }

    private var checkbox: some View {
        Button { send(.toggle(id: item.id)) } label: {
            DSCheckbox(isOn: item.done)
                .frame(width: DS.Layout.touchTarget, height: DS.Layout.touchTarget)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .sensoryFeedback(.success, trigger: item.done) { _, done in done }
        .accessibilityLabel(item.done ? "Đánh dấu chưa xong" : "Đánh dấu đã xong")
        .accessibilityValue(item.done ? "Đã xong" : "Chưa xong")
    }

    private var title: some View {
        Text(item.title)
            .font(DS.Typography.body)
            .strikethrough(item.done, color: DS.Colors.textSecondary)
            .foregroundStyle(item.done ? DS.Colors.textSecondary : DS.Colors.text)
            .lineLimit(3)
            .padding(.vertical, DS.Layout.rowPad)
            .frame(maxWidth: .infinity, minHeight: DS.Layout.touchTarget, alignment: .leading)
            .contentShape(Rectangle())
            .onTapGesture { send(.beginRename(id: item.id)) }
            .accessibilityAddTraits(.isButton)
            .accessibilityHint("Sửa tên việc")
            .accessibilityAction(.default) { send(.beginRename(id: item.id)) }
    }

    @ViewBuilder
    private var trailing: some View {
        if isEditing {
            Button { send(.cancelRename) } label: {
                Image(systemName: "xmark.circle.fill")
                    .font(DS.Typography.body)
                    .foregroundStyle(DS.Colors.icon)
                    .frame(width: DS.Layout.touchTarget, height: DS.Layout.touchTarget)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Huỷ sửa tên")
        } else if item.important {
            // Filled, not just coloured: the state does not rely on colour alone.
            Button { send(.toggleImportant(id: item.id)) } label: {
                Image(systemName: "star.fill")
                    .font(DS.Typography.body)
                    .foregroundStyle(DS.Colors.star)
                    .frame(width: DS.Layout.touchTarget, height: DS.Layout.touchTarget)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .transition(reduceMotion ? AnyTransition.opacity : AnyTransition.scale(scale: 0.6).combined(with: .opacity))
            .accessibilityLabel("Bỏ gắn sao")
        }
    }
}

/// Inline rename. Focuses itself when it appears. Return saves (an error keeps the field
/// open and focused); losing focus keeps a valid edit and drops an invalid one.
private struct RenameField: View {
    let id: UInt64
    @Binding var title: String
    let hasError: Bool
    let onChange: () -> Void
    let send: (TodoListScreenViewAction) -> Void
    @FocusState private var focused: Bool

    var body: some View {
        TextField("Tên việc", text: $title)
            .font(DS.Typography.body)
            .foregroundStyle(DS.Colors.text)
            .focused($focused)
            .submitLabel(.done)
            .onSubmit { send(.commitRename) }
            .onChange(of: title) { onChange() }
            .onChange(of: focused) { _, isFocused in
                if !isFocused { send(.endRename(id: id)) }
            }
            .onChange(of: hasError) { _, rejected in
                if rejected { focused = true } // Return dismissed the keyboard; bring it back
            }
            .onAppear { focused = true }
            .frame(maxWidth: .infinity, minHeight: DS.Layout.touchTarget, alignment: .leading)
            .accessibilityLabel("Sửa tên việc")
    }
}

// MARK: - Previews (mock, light + dark)

#Preview("Có dữ liệu · Sáng") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock.preview))
    }
    .tint(DS.Colors.accent)
    .environment(\.locale, Locale(identifier: "vi_VN"))
    .preferredColorScheme(.light)
}

#Preview("Có dữ liệu · Tối") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock.preview))
    }
    .tint(DS.Colors.accent)
    .environment(\.locale, Locale(identifier: "vi_VN"))
    .preferredColorScheme(.dark)
}

#Preview("Trống · Sáng") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock()))
    }
    .tint(DS.Colors.accent)
    .environment(\.locale, Locale(identifier: "vi_VN"))
    .preferredColorScheme(.light)
}

#Preview("Trống · Tối") {
    NavigationStack {
        TodoListScreen(viewModel: .init(todoService: TodoServiceProxyMock()))
    }
    .tint(DS.Colors.accent)
    .environment(\.locale, Locale(identifier: "vi_VN"))
    .preferredColorScheme(.dark)
}

#Preview("Ăn mừng · Sáng") {
    NavigationStack {
        TodoListScreen(viewModel: celebratingPreviewModel())
    }
    .tint(DS.Colors.accent)
    .environment(\.locale, Locale(identifier: "vi_VN"))
    .preferredColorScheme(.light)
}

#Preview("Ăn mừng · Tối") {
    NavigationStack {
        TodoListScreen(viewModel: celebratingPreviewModel())
    }
    .tint(DS.Colors.accent)
    .environment(\.locale, Locale(identifier: "vi_VN"))
    .preferredColorScheme(.dark)
}

/// "Đang làm" with everything done: the lime brand mark celebrates.
private func celebratingPreviewModel() -> TodoListScreenViewModel {
    let viewModel = TodoListScreenViewModel(todoService: TodoServiceProxyMock(items: [
        .init(id: 1, title: "Đọc kiến trúc Element X", done: true, important: false),
        .init(id: 2, title: "Viết Rust core trước", done: true, important: true),
    ]))
    viewModel.send(.selectFilter(.active))
    return viewModel
}
