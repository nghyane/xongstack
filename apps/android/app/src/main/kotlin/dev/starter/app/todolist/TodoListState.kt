package dev.starter.app.todolist

import dev.starter.core.todo.Todo

/** Smart lists from spec/screens/todo-list.md (pure UI, no core change). */
enum class TodoFilter(val title: String) {
    All("Tất cả"),
    Active("Đang làm"),
    Important("Quan trọng"),
    Completed("Đã xong");

    fun matches(todo: Todo): Boolean = when (this) {
        All -> true
        Active -> !todo.done
        Important -> todo.important
        Completed -> todo.done
    }

    /** Lists that show finished items in a collapsible group at the bottom. */
    val groupsCompleted: Boolean get() = this == All || this == Important
}

data class TodoToast(val id: Long, val message: String, val canUndo: Boolean)

/** Everything the view renders. Immutable; produced by [TodoListPresenter.present]. */
data class TodoListState(
    val items: List<Todo>,
    val filter: TodoFilter,
    val newTitle: String,
    val errorMessage: String?,
    val isImporting: Boolean,
    val showCompleted: Boolean = true,
    val toast: TodoToast? = null,
    /** Just-completed rows stay in the open group briefly (spec: motion "settle"). */
    val settling: Set<Long> = emptySet(),
    val eventSink: (TodoListEvent) -> Unit,
) {
    val visibleItems: List<Todo> get() = items.filter(filter::matches)
    val openItems: List<Todo>
        get() = if (filter.groupsCompleted) visibleItems.filter { !it.done || it.id in settling } else visibleItems
    val completedItems: List<Todo>
        get() = if (filter.groupsCompleted) visibleItems.filter { it.done && it.id !in settling } else emptyList()
    val doneCount: Int get() = items.count { it.done }
    val remainingCount: Int get() = items.size - doneCount
    val progress: Float get() = if (items.isEmpty()) 0f else doneCount.toFloat() / items.size
    fun count(filter: TodoFilter): Int = items.count(filter::matches)
}

/** Everything the user can do on this screen. */
sealed interface TodoListEvent {
    data class UpdateTitle(val title: String) : TodoListEvent
    data object Add : TodoListEvent
    data class SelectFilter(val filter: TodoFilter) : TodoListEvent
    data class Toggle(val id: Long) : TodoListEvent
    data class ToggleImportant(val id: Long) : TodoListEvent
    data class Remove(val id: Long) : TodoListEvent
    data object ClearCompleted : TodoListEvent
    data object ImportSamples : TodoListEvent
    data object Undo : TodoListEvent
    data object DismissToast : TodoListEvent
    data object ToggleCompletedGroup : TodoListEvent
}
