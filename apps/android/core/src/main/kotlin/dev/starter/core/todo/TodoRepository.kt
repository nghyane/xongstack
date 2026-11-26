package dev.starter.core.todo

import kotlinx.coroutines.flow.StateFlow

/** Kotlin domain model. Screens never see the generated `TodoItem`. */
data class Todo(val id: Long, val title: String, val done: Boolean, val important: Boolean = false)

sealed interface TodoFailure {
    data object EmptyTitle : TodoFailure
    data class TitleTooLong(val max: Int) : TodoFailure
    data object NotFound : TodoFailure
    /** Saving or loading failed; nothing changed. [reason] is for logs, not for the user. */
    data class Storage(val reason: String) : TodoFailure
    data class Unknown(val cause: Throwable) : TodoFailure
}

class TodoException(val failure: TodoFailure) : Exception(failure.toString())

/**
 * App-facing todo API (Element X: `libraries/matrix/api`). Implemented by [RustTodoRepository];
 * tests use a Fake. Every call returns [Result]; failures carry a [TodoException].
 */
interface TodoRepository {
    val items: StateFlow<List<Todo>>

    /** The saved list could not be read at launch (left untouched): this session is not saved. */
    val openFailed: Boolean get() = false

    fun add(title: String): Result<Todo>
    fun toggle(id: Long): Result<Todo>
    fun toggleImportant(id: Long): Result<Todo>
    /** Renames an item; the title is validated (trimmed, not empty, not too long) like [add]. */
    fun rename(id: Long, title: String): Result<Todo>
    /** Removes an item; the repository keeps an undo token for [undoLastRemoval]. */
    fun remove(id: Long): Result<Unit>
    /** Removes finished items, returns how many were removed (undoable). */
    fun clearCompleted(): Result<Int>
    /**
     * Restores what the last [remove] / [clearCompleted] took out; success if there was nothing
     * to undo. On failure the token is kept, so Undo can be tried again.
     */
    fun undoLastRemoval(): Result<Unit>
    suspend fun importSamples(count: Int): Result<Int>

    /** Releases native resources. Call when the owning scope ends. */
    fun close()
}
