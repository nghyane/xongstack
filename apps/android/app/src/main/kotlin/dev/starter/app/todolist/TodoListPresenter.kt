package dev.starter.app.todolist

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import dev.starter.app.designsystem.AppMotion
import dev.starter.core.todo.TodoException
import dev.starter.core.todo.TodoFailure
import dev.starter.core.todo.TodoRepository
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** Presenter pattern from Element X: a @Composable function that returns State (no ViewModel). */
fun interface Presenter<State> {
    @Composable
    fun present(): State
}

class TodoListPresenter(private val repository: TodoRepository) : Presenter<TodoListState> {
    @Composable
    override fun present(): TodoListState {
        val scope = rememberCoroutineScope()
        val items by repository.items.collectAsState()
        var filter by remember { mutableStateOf(TodoFilter.All) }
        var newTitle by remember { mutableStateOf("") }
        var errorMessage by remember { mutableStateOf<String?>(null) }
        var isImporting by remember { mutableStateOf(false) }
        var showCompleted by remember { mutableStateOf(true) }
        var toast by remember { mutableStateOf<TodoToast?>(null) }
        var settling by remember { mutableStateOf(emptySet<Long>()) }
        var editingId by remember { mutableStateOf<Long?>(null) }
        var editTitle by remember { mutableStateOf("") }
        var editError by remember { mutableStateOf<String?>(null) }

        // Auto-dismiss the toast; restarting on a new toast id resets the timer.
        LaunchedEffect(toast?.id) {
            if (toast != null) {
                delay(TOAST_MILLIS)
                toast = null
            }
        }

        fun showToast(message: String, canUndo: Boolean) {
            toast = TodoToast(System.nanoTime(), message, canUndo)
        }

        fun endRename() {
            editingId = null
            editTitle = ""
            editError = null
        }

        fun handleEvent(event: TodoListEvent) {
            when (event) {
                is TodoListEvent.UpdateTitle -> {
                    newTitle = event.title
                    errorMessage = null // typing clears a stale validation error
                }
                TodoListEvent.Add -> repository.add(newTitle)
                    .onSuccess { todo ->
                        newTitle = ""
                        errorMessage = null
                        if (!filter.matches(todo)) filter = TodoFilter.All
                    }
                    .onFailure { errorMessage = it.toMessage() }
                is TodoListEvent.SelectFilter -> {
                    if (event.filter != filter) endRename() // as on desktop: switching lists ends editing
                    filter = event.filter
                }
                is TodoListEvent.Toggle -> repository.toggle(event.id).onSuccess { todo ->
                    if (todo.done && filter.groupsCompleted) {
                        settling = settling + todo.id
                        scope.launch {
                            delay(AppMotion.SLOW * 2L)
                            settling = settling - todo.id
                        }
                    }
                }
                is TodoListEvent.ToggleImportant -> repository.toggleImportant(event.id)
                is TodoListEvent.Remove -> {
                    val title = items.find { it.id == event.id }?.title.orEmpty()
                    if (editingId == event.id) endRename()
                    repository.remove(event.id).onSuccess { showToast("Đã xoá “${title.ellipsize(32)}”", canUndo = true) }
                }
                TodoListEvent.ClearCompleted -> {
                    if (items.any { it.id == editingId && it.done }) endRename()
                    val count = repository.clearCompleted()
                    if (count > 0) showToast("Đã xoá $count việc đã xong", canUndo = true)
                }
                TodoListEvent.Undo -> {
                    repository.undoLastRemoval()
                    toast = null
                }
                TodoListEvent.DismissToast -> toast = null
                TodoListEvent.ToggleCompletedGroup -> showCompleted = !showCompleted
                TodoListEvent.ImportSamples -> scope.launch {
                    isImporting = true
                    repository.importSamples(3).onFailure { errorMessage = it.toMessage() }
                    isImporting = false
                }
                is TodoListEvent.BeginRename -> {
                    if (editingId == event.id) return
                    val todo = items.find { it.id == event.id } ?: return
                    // Moving to another row keeps a valid edit of the previous one (like blur).
                    editingId?.let { repository.rename(it, editTitle) }
                    editingId = todo.id
                    editTitle = todo.title
                    editError = null
                }
                is TodoListEvent.UpdateRename -> {
                    editTitle = event.title
                    editError = null // typing clears a stale validation error
                }
                TodoListEvent.CommitRename -> {
                    val id = editingId ?: return
                    repository.rename(id, editTitle)
                        .onSuccess { endRename() }
                        .onFailure { editError = it.toMessage() }
                }
                TodoListEvent.CancelRename -> endRename()
                is TodoListEvent.EndRename -> if (editingId == event.id) {
                    repository.rename(event.id, editTitle)
                    endRename()
                }
            }
        }

        return TodoListState(
            items = items,
            filter = filter,
            newTitle = newTitle,
            errorMessage = errorMessage,
            isImporting = isImporting,
            showCompleted = showCompleted,
            toast = toast,
            settling = settling,
            // A row that vanished (deleted elsewhere) is not being edited any more.
            editingId = editingId?.takeIf { id -> items.any { it.id == id } },
            editTitle = editTitle,
            editError = editError,
            eventSink = ::handleEvent,
        )
    }

    companion object {
        const val TOAST_MILLIS = 5_000L
    }
}

private fun String.ellipsize(max: Int): String = if (length <= max) this else take(max - 1) + "…"

private fun Throwable.toMessage(): String = when (val f = (this as? TodoException)?.failure) {
    TodoFailure.EmptyTitle -> "Hãy nhập nội dung công việc."
    is TodoFailure.TitleTooLong -> "Nội dung quá dài (tối đa ${f.max} ký tự)."
    TodoFailure.NotFound -> "Công việc này không còn tồn tại."
    is TodoFailure.Unknown, null -> message ?: "Đã có lỗi xảy ra."
}
