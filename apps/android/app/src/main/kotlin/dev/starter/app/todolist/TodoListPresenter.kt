package dev.starter.app.todolist

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import dev.starter.core.todo.TodoException
import dev.starter.core.todo.TodoFailure
import dev.starter.core.todo.TodoRepository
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

        fun handleEvent(event: TodoListEvent) {
            when (event) {
                is TodoListEvent.UpdateTitle -> newTitle = event.title
                TodoListEvent.Add -> repository.add(newTitle)
                    .onSuccess {
                        newTitle = ""
                        errorMessage = null
                        if (filter == TodoFilter.Completed || filter == TodoFilter.Important) filter = TodoFilter.All
                    }
                    .onFailure { errorMessage = it.toMessage() }
                is TodoListEvent.SelectFilter -> filter = event.filter
                is TodoListEvent.Toggle -> repository.toggle(event.id)
                is TodoListEvent.ToggleImportant -> repository.toggleImportant(event.id)
                is TodoListEvent.Remove -> repository.remove(event.id)
                TodoListEvent.ClearCompleted -> repository.clearCompleted()
                TodoListEvent.ImportSamples -> scope.launch {
                    isImporting = true
                    repository.importSamples(3).onFailure { errorMessage = it.toMessage() }
                    isImporting = false
                }
            }
        }

        return TodoListState(
            items = items,
            filter = filter,
            newTitle = newTitle,
            errorMessage = errorMessage,
            isImporting = isImporting,
            eventSink = ::handleEvent,
        )
    }
}

private fun Throwable.toMessage(): String = when (val f = (this as? TodoException)?.failure) {
    TodoFailure.EmptyTitle -> "Hãy nhập nội dung công việc."
    is TodoFailure.TitleTooLong -> "Nội dung quá dài (tối đa ${f.max} ký tự)."
    TodoFailure.NotFound -> "Công việc này không còn tồn tại."
    is TodoFailure.Unknown, null -> message ?: "Đã có lỗi xảy ra."
}
