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

    /**
     * (title, body) of the empty state; desktop copy (`Filter::empty_copy`), except that
     * "Tất cả" points down: the composer is at the bottom on mobile and IME Done says "Xong".
     */
    val emptyCopy: Pair<String, String>
        get() = when (this) {
            All -> "Bắt đầu từ một việc nhỏ" to "Gõ vào ô bên dưới rồi nhấn Xong."
            Active -> "Xong hết rồi" to "Nghỉ tay chút đi."
            Important -> "Chưa có việc quan trọng" to "Gắn sao để việc gấp nổi lên đây."
            Completed -> "Chưa xong việc nào" to "Tick một việc — nhẹ cả người."
        }
}

/** [canUndo]: offers "Hoàn tác". [sticky]: stays until replaced (nothing is being saved). */
data class TodoToast(val id: Long, val message: String, val canUndo: Boolean, val sticky: Boolean = false)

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
    /** Row being renamed in place, its draft title and its validation error. */
    val editingId: Long? = null,
    val editTitle: String = "",
    val editError: String? = null,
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

    /** Header subtitle, as on desktop (`TodoModel::header`). */
    val subtitle: String
        get() = when {
            remainingCount == 0 && doneCount == 0 -> "Chưa có việc nào"
            remainingCount == 0 -> "Xong cả $doneCount việc"
            doneCount == 0 -> "Còn $remainingCount việc"
            else -> "Còn $remainingCount việc · xong $doneCount"
        }

    /** No progress indicator on an empty list (a 0% ring says nothing). */
    val showsProgress: Boolean get() = items.isNotEmpty()

    /**
     * The empty state celebrates (done dot) when everything is done — "Đang làm" is
     * empty and something was finished — not when nothing exists (desktop `celebrates`).
     */
    val celebrates: Boolean get() = filter == TodoFilter.Active && doneCount > 0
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

    /** Tap on a title (or "Sửa tên việc" in the menu): edit it in place. */
    data class BeginRename(val id: Long) : TodoListEvent
    data class UpdateRename(val title: String) : TodoListEvent
    /** IME Done: save; a validation error keeps the editor open with [TodoListState.editError]. */
    data object CommitRename : TodoListEvent
    /** Back: leave without saving. */
    data object CancelRename : TodoListEvent
    /** The editor of [id] lost focus: keep a valid edit, drop an invalid one (desktop: blur). */
    data class EndRename(val id: Long) : TodoListEvent
}
