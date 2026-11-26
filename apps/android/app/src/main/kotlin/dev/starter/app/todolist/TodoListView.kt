package dev.starter.app.todolist

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyItemScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.IconButton
import androidx.compose.material3.LargeTopAppBar
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxDefaults
import androidx.compose.material3.SwipeToDismissBoxState
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.TopAppBarScrollBehavior
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp
import dev.starter.app.BuildConfig
import dev.starter.app.R
import dev.starter.app.designsystem.AppDropdownMenu
import dev.starter.app.designsystem.AppEasing
import dev.starter.app.designsystem.AppIcon
import dev.starter.app.designsystem.AppLayout
import dev.starter.app.designsystem.AppMenuItem
import dev.starter.app.designsystem.AppMotion
import dev.starter.app.designsystem.AppRadius
import dev.starter.app.designsystem.AppSnackbarHost
import dev.starter.app.designsystem.AppTheme
import dev.starter.app.designsystem.ComposerField
import dev.starter.app.designsystem.EmptyState
import dev.starter.app.designsystem.FieldError
import dev.starter.app.designsystem.GhostButton
import dev.starter.app.designsystem.GroupHeader
import dev.starter.app.designsystem.InlineTextField
import dev.starter.app.designsystem.ListChip
import dev.starter.app.designsystem.ListChipInset
import dev.starter.app.designsystem.ProgressRing
import dev.starter.app.designsystem.REDUCED_FADE_MILLIS
import dev.starter.app.designsystem.RoundCheckbox
import dev.starter.app.designsystem.TouchLayout
import dev.starter.app.designsystem.appSpring
import dev.starter.app.designsystem.appTween
import dev.starter.core.todo.Todo
import kotlinx.coroutines.launch

/*
 * Stateless: renders [TodoListState] and forwards input to its eventSink.
 * Behaviour: spec/screens/todo-list.md. Look: docs/DESIGN.md (Mobile column) — Material 3
 * structure, components from designsystem/, no colours chosen here.
 *
 *   LargeTopAppBar (title = list name, overflow menu)            canvas
 *   subtitle "Còn n việc · xong m" + completion pie                canvas
 *   chips: Tất cả · Đang làm · Quan trọng · Đã xong                canvas
 *   ┌ panel ───────────────────────────────────────────────────┐ surface, radius lg on top
 *   │ ○  title                                              ★  │ swipe → star, ← delete
 *   │ ⌄  Đã xong · n                                   Xoá hết │ long press → menu
 *   │ ●  ~~done title~~                                        │ tap title → rename
 *   └──────────────────────────────────────────────────────────┘
 *        ( +  Việc gì tiếp theo?                           ↑ )    floating composer pill
 */

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TodoListView(state: TodoListState, modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    val scrollBehavior = TopAppBarDefaults.exitUntilCollapsedScrollBehavior()
    val snackbars = remember { SnackbarHostState() }

    ToastEffect(state.toast, snackbars, state.eventSink)
    // Back while renaming = Esc on desktop (the keyboard, if open, takes the first back).
    BackHandler(enabled = state.editingId != null) { state.eventSink(TodoListEvent.CancelRename) }

    Scaffold(
        modifier = modifier
            .fillMaxSize()
            .nestedScroll(scrollBehavior.nestedScrollConnection),
        topBar = { TopBar(state, scrollBehavior) },
        bottomBar = { ComposerDock(state) },
        snackbarHost = { AppSnackbarHost(snackbars) },
        containerColor = c.canvas,
        contentColor = c.text,
    ) { padding ->
        Column(Modifier.fillMaxSize().padding(top = padding.calculateTopPadding())) {
            Summary(state)
            FilterChips(state)
            // The list runs under the floating composer; its bottom padding keeps the last
            // row reachable above it.
            TodoList(
                state = state,
                bottomPadding = padding.calculateBottomPadding(),
                modifier = Modifier.weight(1f),
            )
        }
    }
}

/** Undo toast through the M3 snackbar host; the presenter owns its 5s lifetime. */
@Composable
private fun ToastEffect(toast: TodoToast?, hostState: SnackbarHostState, eventSink: (TodoListEvent) -> Unit) {
    val sink by rememberUpdatedState(eventSink)
    // A new id (or null) cancels the previous showSnackbar, which removes that snackbar.
    LaunchedEffect(toast?.id) {
        if (toast == null) return@LaunchedEffect
        val result = hostState.showSnackbar(
            message = toast.message,
            actionLabel = if (toast.canUndo) "Hoàn tác" else null,
            duration = SnackbarDuration.Indefinite,
        )
        when (result) {
            SnackbarResult.ActionPerformed -> sink(TodoListEvent.Undo)
            SnackbarResult.Dismissed -> sink(TodoListEvent.DismissToast)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun TopBar(state: TodoListState, scrollBehavior: TopAppBarScrollBehavior) {
    val c = AppTheme.colors
    LargeTopAppBar(
        title = { Text(state.filter.title, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        actions = { TopBarActions(state) },
        colors = TopAppBarDefaults.topAppBarColors(
            containerColor = c.canvas,
            scrolledContainerColor = c.canvas,
            navigationIconContentColor = c.icon,
            titleContentColor = c.text,
            actionIconContentColor = c.icon,
        ),
        scrollBehavior = scrollBehavior,
    )
}

@Composable
private fun TopBarActions(state: TodoListState) {
    var open by remember { mutableStateOf(false) }
    if (state.isImporting) {
        CircularProgressIndicator(Modifier.size(AppLayout.ring), color = AppTheme.colors.accent, strokeWidth = 2.dp)
    }
    Box {
        IconButton(onClick = { open = true }) {
            AppIcon(R.drawable.ic_ellipsis, contentDescription = "Tuỳ chọn khác")
        }
        AppDropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            AppMenuItem("Xoá mọi việc đã xong", R.drawable.ic_trash, enabled = state.doneCount > 0, danger = true) {
                open = false
                state.eventSink(TodoListEvent.ClearCompleted)
            }
            if (BuildConfig.DEBUG) { // developer affordance
                AppMenuItem("Thêm việc mẫu", R.drawable.ic_sparkles, enabled = !state.isImporting) {
                    open = false
                    state.eventSink(TodoListEvent.ImportSamples)
                }
            }
        }
    }
}

/** Subtitle under the large title (same page margin), with the completion ring. */
@Composable
private fun Summary(state: TodoListState) {
    Row(
        Modifier
            .fillMaxWidth()
            .padding(horizontal = TouchLayout.page)
            .padding(bottom = AppLayout.gap),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(AppLayout.stack),
    ) {
        Text(state.subtitle, style = AppTheme.type.callout, color = AppTheme.colors.textSecondary)
        if (state.showsProgress) ProgressRing(state.progress)
    }
}

/**
 * The four lists, wrapping onto a second line instead of scrolling: a scrolled-off chip showed
 * as a 3dp sliver at the edge (read as a clipping bug), and desktop wraps too.
 */
@Composable
private fun FilterChips(state: TodoListState) {
    FlowRow(
        Modifier
            .fillMaxWidth()
            .padding(start = TouchLayout.page - ListChipInset, end = TouchLayout.page),
        horizontalArrangement = Arrangement.spacedBy(AppLayout.tight),
    ) {
        TodoFilter.entries.forEach { filter ->
            ListChip(
                label = filter.title,
                count = state.count(filter),
                icon = filter.icon,
                selected = filter == state.filter,
                onClick = { state.eventSink(TodoListEvent.SelectFilter(filter)) },
            )
        }
    }
}

private val PanelShape = RoundedCornerShape(topStart = AppRadius.lg, topEnd = AppRadius.lg)

@Composable
private fun TodoList(state: TodoListState, bottomPadding: Dp, modifier: Modifier = Modifier) {
    LazyColumn(
        modifier = modifier
            .fillMaxWidth()
            .padding(top = AppLayout.stack)
            .clip(PanelShape)
            .background(AppTheme.colors.surface),
        contentPadding = PaddingValues(top = AppLayout.stack, bottom = bottomPadding + AppLayout.stack),
    ) {
        if (state.visibleItems.isEmpty()) {
            item(key = "empty") { Empty(state, itemMotion()) }
        }
        items(state.openItems, key = { it.id }) { todo -> SwipeRow(todo, state, itemMotion()) }
        val done = state.completedItems
        if (done.isNotEmpty()) {
            item(key = "completed-header") {
                GroupHeader(
                    label = "Đã xong",
                    count = done.size,
                    open = state.showCompleted,
                    onToggle = { state.eventSink(TodoListEvent.ToggleCompletedGroup) },
                    modifier = itemMotion().padding(top = AppLayout.stack),
                    action = { GhostButton("Xoá hết", onClick = { state.eventSink(TodoListEvent.ClearCompleted) }) },
                )
            }
            if (state.showCompleted) {
                items(done, key = { it.id }) { todo -> SwipeRow(todo, state, itemMotion()) }
            }
        }
    }
}

/**
 * Row placement (standard) and fade in/out; reduced motion keeps only a 100ms fade.
 * Removal commits to the core at once; the fade-out runs on the leaving item.
 */
@Composable
private fun LazyItemScope.itemMotion(): Modifier =
    if (AppTheme.reduceMotion) {
        Modifier.animateItem(
            fadeInSpec = tween(REDUCED_FADE_MILLIS),
            placementSpec = null,
            fadeOutSpec = tween(REDUCED_FADE_MILLIS),
        )
    } else {
        Modifier.animateItem(
            fadeInSpec = tween(AppMotion.SLOW, easing = AppEasing.Decelerate),
            placementSpec = tween(AppMotion.BASE, easing = AppEasing.Standard),
            fadeOutSpec = tween(AppMotion.BASE, easing = AppEasing.Standard),
        )
    }

/** No button: the composer right below is the action (as on desktop). */
@Composable
private fun Empty(state: TodoListState, modifier: Modifier = Modifier) {
    val (title, body) = state.filter.emptyCopy
    EmptyState(
        icon = state.filter.emptyIcon,
        title = title,
        body = body,
        modifier = modifier,
        celebrate = state.celebrates,
    )
}

/** Swipe right = star / unstar (the row comes back), swipe left = delete (undo in the snackbar). */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SwipeRow(todo: Todo, state: TodoListState, modifier: Modifier = Modifier) {
    val sink by rememberUpdatedState(state.eventSink)
    val editing = state.editingId == todo.id
    val scope = rememberCoroutineScope()
    // Not saveable on purpose: LazyColumn restores saved state by item key, so a deleted row
    // brought back by Undo would come back "dismissed" and delete itself again.
    val threshold = SwipeToDismissBoxDefaults.positionalThreshold
    val dismiss = remember(todo.id) { SwipeToDismissBoxState(SwipeToDismissBoxValue.Settled, threshold) }
    // Stable: SwipeToDismissBox re-runs onDismiss when the lambda changes while dismissed.
    val onDismiss: (SwipeToDismissBoxValue) -> Unit = remember(todo.id, dismiss) {
        { direction ->
            when (direction) {
                SwipeToDismissBoxValue.StartToEnd -> {
                    sink(TodoListEvent.ToggleImportant(todo.id))
                    scope.launch { dismiss.reset() } // not a dismissal: bring the row back
                }
                SwipeToDismissBoxValue.EndToStart -> {
                    sink(TodoListEvent.Remove(todo.id))
                    // Deleted: the row leaves the list. Not deleted (save failed): it comes back.
                    scope.launch { dismiss.reset() }
                }
                SwipeToDismissBoxValue.Settled -> Unit
            }
        }
    }
    SwipeToDismissBox(
        state = dismiss,
        backgroundContent = { SwipeBackground(dismiss.dismissDirection, todo.important) },
        modifier = modifier,
        gesturesEnabled = !editing,
        onDismiss = onDismiss,
    ) {
        TodoRow(todo, state)
    }
}

/** Filled action under the row: star = `starFill`, delete = `dangerFill`, ink `onFill`. */
@Composable
private fun SwipeBackground(direction: SwipeToDismissBoxValue, important: Boolean) {
    val c = AppTheme.colors
    if (direction == SwipeToDismissBoxValue.Settled) return
    val star = direction == SwipeToDismissBoxValue.StartToEnd
    Row(
        Modifier
            .fillMaxSize()
            .background(if (star) c.starFill else c.dangerFill)
            .padding(horizontal = AppLayout.sectionGap),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = if (star) Arrangement.Start else Arrangement.End,
    ) {
        if (star) {
            AppIcon(if (important) R.drawable.ic_star_off else R.drawable.ic_star_filled, contentDescription = null, tint = c.onFill)
            Spacer(Modifier.width(AppLayout.stack))
            Text(if (important) "Bỏ gắn sao" else "Gắn sao", style = AppTheme.type.calloutStrong, color = c.onFill)
        } else {
            Text("Xoá", style = AppTheme.type.calloutStrong, color = c.onFill)
            Spacer(Modifier.width(AppLayout.stack))
            AppIcon(R.drawable.ic_trash, contentDescription = null, tint = c.onFill)
        }
    }
}

/**
 * checkbox · title (or the inline editor) · filled star when important. Tap = rename,
 * long press = menu, only the checkbox ticks (no accidental completes).
 */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun TodoRow(todo: Todo, state: TodoListState) {
    val c = AppTheme.colors
    val reduce = AppTheme.reduceMotion
    val sink = state.eventSink
    val editing = state.editingId == todo.id
    val haptics = LocalHapticFeedback.current
    var menuOpen by remember { mutableStateOf(false) }
    val shape = RoundedCornerShape(AppRadius.md)
    val titleColor by animateColorAsState(
        if (todo.done) c.textSecondary else c.text,
        appTween(AppMotion.BASE, reduce),
        label = "title",
    )
    val starLabel = if (todo.important) "Bỏ gắn sao" else "Gắn sao"

    // Opaque: the swipe background sits behind this.
    Column(Modifier.background(c.surface)) {
        Box {
            Row(
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = TouchLayout.rowInset)
                    .clip(shape)
                    // Editing: tonal fill, no border (rows never get borders).
                    .background(if (editing) c.hover else Color.Transparent)
                    .combinedClickable(
                        enabled = !editing,
                        onClickLabel = "Sửa tên việc",
                        onLongClickLabel = "Mở menu",
                        onLongClick = { menuOpen = true },
                        onClick = { sink(TodoListEvent.BeginRename(todo.id)) },
                    )
                    // Swipes are not reachable with TalkBack: offer them as actions.
                    .semantics {
                        customActions = listOf(
                            CustomAccessibilityAction(starLabel) { sink(TodoListEvent.ToggleImportant(todo.id)); true },
                            CustomAccessibilityAction("Xoá việc") { sink(TodoListEvent.Remove(todo.id)); true },
                        )
                    }
                    .heightIn(min = TouchLayout.row),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                RoundCheckbox(
                    checked = todo.done,
                    onCheckedChange = { checked ->
                        if (checked) haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                        sink(TodoListEvent.Toggle(todo.id))
                    },
                    contentDescription = todo.title,
                )
                Spacer(Modifier.width(TouchLayout.gap))
                if (editing) {
                    InlineTextField(
                        value = state.editTitle,
                        onValueChange = { sink(TodoListEvent.UpdateRename(it)) },
                        onDone = { sink(TodoListEvent.CommitRename) },
                        onFocusLost = { sink(TodoListEvent.EndRename(todo.id)) },
                        modifier = Modifier
                            .weight(1f)
                            .padding(vertical = AppLayout.stack)
                            .semantics { contentDescription = "Tên việc" },
                    )
                    Spacer(Modifier.width(AppLayout.gap))
                } else {
                    Text(
                        todo.title,
                        style = AppTheme.type.body,
                        color = titleColor,
                        textDecoration = if (todo.done) TextDecoration.LineThrough else null,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier
                            .weight(1f)
                            .padding(vertical = AppLayout.stack),
                    )
                    StarMark(visible = todo.important, onClick = { sink(TodoListEvent.ToggleImportant(todo.id)) })
                    if (!todo.important) Spacer(Modifier.width(AppLayout.gap))
                }
            }
            RowMenu(todo, expanded = menuOpen, onDismiss = { menuOpen = false }, sink = sink)
        }
        if (editing) {
            FieldError(
                state.editError,
                Modifier.padding(start = TouchLayout.text, top = AppLayout.tight, bottom = AppLayout.tight),
            )
        }
    }
}

/** Filled star (shape + colour, never colour alone); pops in when turned on. */
@Composable
private fun StarMark(visible: Boolean, onClick: () -> Unit) {
    val reduce = AppTheme.reduceMotion
    AnimatedVisibility(
        visible = visible,
        enter = if (reduce) fadeIn(tween(REDUCED_FADE_MILLIS)) else scaleIn(appSpring(false), initialScale = 0.6f) + fadeIn(tween(AppMotion.FAST)),
        exit = fadeOut(tween(if (reduce) REDUCED_FADE_MILLIS else AppMotion.FAST)),
    ) {
        IconButton(onClick = onClick) {
            AppIcon(R.drawable.ic_star_filled, contentDescription = "Bỏ gắn sao", tint = AppTheme.colors.star)
        }
    }
}

/** Long-press menu: the same commands as the desktop context menu. */
@Composable
private fun RowMenu(todo: Todo, expanded: Boolean, onDismiss: () -> Unit, sink: (TodoListEvent) -> Unit) {
    AppDropdownMenu(
        expanded = expanded,
        onDismissRequest = onDismiss,
        offset = DpOffset(TouchLayout.text, 0.dp),
    ) {
        AppMenuItem(
            if (todo.done) "Đánh dấu chưa xong" else "Đánh dấu đã xong",
            if (todo.done) R.drawable.ic_circle else R.drawable.ic_circle_check,
        ) {
            onDismiss()
            sink(TodoListEvent.Toggle(todo.id))
        }
        AppMenuItem(
            if (todo.important) "Bỏ gắn sao" else "Gắn sao",
            if (todo.important) R.drawable.ic_star_off else R.drawable.ic_star,
        ) {
            onDismiss()
            sink(TodoListEvent.ToggleImportant(todo.id))
        }
        AppMenuItem("Sửa tên việc", R.drawable.ic_pencil) {
            onDismiss()
            sink(TodoListEvent.BeginRename(todo.id))
        }
        HorizontalDivider(Modifier.padding(vertical = AppLayout.tight), color = AppTheme.colors.border)
        AppMenuItem("Xoá việc", R.drawable.ic_trash, danger = true) {
            onDismiss()
            sink(TodoListEvent.Remove(todo.id))
        }
    }
}

/**
 * Floating composer docked at the bottom, above the keyboard and the navigation bar. The
 * list fades out under it so the error line above the pill stays readable.
 */
@Composable
private fun ComposerDock(state: TodoListState) {
    val c = AppTheme.colors
    Box(
        Modifier
            .fillMaxWidth()
            .background(Brush.verticalGradient(0f to c.surface.copy(alpha = 0f), 0.35f to c.surface))
            .navigationBarsPadding()
            .imePadding()
            .padding(start = TouchLayout.rowInset, end = TouchLayout.rowInset, top = AppLayout.gap, bottom = AppLayout.stack),
    ) {
        ComposerField(
            value = state.newTitle,
            onValueChange = { state.eventSink(TodoListEvent.UpdateTitle(it)) },
            onSubmit = { state.eventSink(TodoListEvent.Add) },
            placeholder = "Việc gì tiếp theo?",
            error = state.errorMessage,
        )
    }
}

/** List icons, as on desktop (`commands::list_icon`). */
private val TodoFilter.icon: Int
    get() = when (this) {
        TodoFilter.All -> R.drawable.ic_inbox
        TodoFilter.Active -> R.drawable.ic_circle
        TodoFilter.Important -> R.drawable.ic_star
        TodoFilter.Completed -> R.drawable.ic_circle_check
    }

/** Empty-state icons, as on desktop (`empty_icon`). */
private val TodoFilter.emptyIcon: Int
    get() = when (this) {
        TodoFilter.All -> R.drawable.ic_sparkles
        TodoFilter.Active -> R.drawable.ic_party_popper
        TodoFilter.Important -> R.drawable.ic_star
        TodoFilter.Completed -> R.drawable.ic_list_todo
    }

// ---------------------------------------------------------------------------------------
// Previews: with data and empty, light and dark (+ renaming with an error)
// ---------------------------------------------------------------------------------------

private val previewItems = listOf(
    Todo(1, "Viết Rust core trước", done = false, important = true),
    Todo(2, "Hoàn thiện giao diện Android", done = false),
    Todo(3, "Đóng gói AAR cho Android", done = false),
    Todo(4, "Đọc kiến trúc Element X", done = true),
)

private fun previewState(items: List<Todo>) = TodoListState(items, TodoFilter.All, "", null, false) {}

@Preview(name = "Danh sách · sáng", heightDp = 780)
@Composable
private fun TodoListLightPreview() = AppTheme(darkTheme = false) { TodoListView(previewState(previewItems)) }

@Preview(name = "Danh sách · tối", heightDp = 780)
@Composable
private fun TodoListDarkPreview() = AppTheme(darkTheme = true) { TodoListView(previewState(previewItems)) }

@Preview(name = "Trống · sáng", heightDp = 780)
@Composable
private fun TodoListEmptyLightPreview() = AppTheme(darkTheme = false) { TodoListView(previewState(emptyList())) }

@Preview(name = "Trống · tối", heightDp = 780)
@Composable
private fun TodoListEmptyDarkPreview() = AppTheme(darkTheme = true) { TodoListView(previewState(emptyList())) }

@Preview(name = "Xong hết · tối", heightDp = 780)
@Composable
private fun TodoListCelebratePreview() = AppTheme(darkTheme = true) {
    TodoListView(previewState(previewItems.map { it.copy(done = true) }).copy(filter = TodoFilter.Active))
}

@Preview(name = "Sửa tên · lỗi · sáng", heightDp = 780)
@Composable
private fun TodoListRenamePreview() = AppTheme(darkTheme = false) {
    TodoListView(
        previewState(previewItems).copy(
            newTitle = "Gửi bản build",
            editingId = 2,
            editTitle = "",
            editError = "Hãy nhập nội dung công việc.",
        ),
    )
}
