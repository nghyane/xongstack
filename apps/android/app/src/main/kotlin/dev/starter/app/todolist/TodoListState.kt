package dev.starter.app.todolist

import dev.starter.core.todo.Todo

/** Everything the view renders. Immutable; produced by [TodoListPresenter.present]. */
data class TodoListState(
    val items: List<Todo>,
    val newTitle: String,
    val errorMessage: String?,
    val isImporting: Boolean,
    val eventSink: (TodoListEvent) -> Unit,
) {
    val remainingCount: Int get() = items.count { !it.done }
}

/** Everything the user can do on this screen. */
sealed interface TodoListEvent {
    data class UpdateTitle(val title: String) : TodoListEvent
    data object Add : TodoListEvent
    data class Toggle(val id: Long) : TodoListEvent
    data class Remove(val id: Long) : TodoListEvent
    data object ClearCompleted : TodoListEvent
    data object ImportSamples : TodoListEvent
}
