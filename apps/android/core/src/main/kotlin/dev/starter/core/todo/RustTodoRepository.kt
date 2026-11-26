package dev.starter.core.todo

import dev.starter.core.TaskHandle
import dev.starter.core.TodoItem
import dev.starter.core.TodoListListener
import dev.starter.core.TodoListUpdate
import dev.starter.core.TodoRemoval
import dev.starter.core.TodoService
import dev.starter.core.TodoServiceException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlin.coroutines.cancellation.CancellationException

/**
 * Wraps the Rust `TodoService` (Element X: `RustMatrixClient`).
 * - Pass `TodoService.open(path)` to keep the list between launches (see [openService]);
 *   the default in-memory service is for tests and previews.
 * - The diff stream is collected on [ioDispatcher]. Mutations are synchronous FFI calls on the
 *   caller's thread (each saves a small JSON file) and return [Result].
 * - Rust listener -> [Channel] -> diffs applied to a [StateFlow] on [ioDispatcher].
 * - [close] cancels the subscription and destroys the native object, which frees the saved
 *   file at once (it can be reopened right after).
 */
class RustTodoRepository(
    private val service: TodoService = TodoService(),
    private val ioDispatcher: CoroutineDispatcher = Dispatchers.IO,
    override val openFailed: Boolean = false,
) : TodoRepository {
    private val scope = CoroutineScope(SupervisorJob() + ioDispatcher)
    private var lastRemoval: TodoRemoval? = null
    private val _items = MutableStateFlow<List<Todo>>(emptyList())
    override val items: StateFlow<List<Todo>> = _items.asStateFlow()
    private val updates = Channel<List<TodoListUpdate>>(Channel.UNLIMITED)

    // Subscribed here, on the constructing thread, not inside a coroutine: a native call still
    // running on another thread delays `destroy()`, and with it the release of the file lock.
    private val subscription: TaskHandle = service.subscribe(object : TodoListListener {
        override fun onUpdate(updates: List<TodoListUpdate>) {
            this@RustTodoRepository.updates.trySend(updates)
        }
    })

    init {
        scope.launch {
            var mirror = emptyList<TodoItem>()
            for (batch in updates) {
                mirror = batch.fold(mirror) { acc, update -> acc.applyUpdate(update) }
                _items.value = mirror.map { it.toTodo() }
            }
        }
    }

    override fun add(title: String) = catching { service.add(title).toTodo() }
    override fun toggle(id: Long) = catching { service.toggle(id.toULong()).toTodo() }
    override fun toggleImportant(id: Long) = catching { service.toggleImportant(id.toULong()).toTodo() }
    override fun rename(id: Long, title: String) = catching { service.rename(id.toULong(), title).toTodo() }
    override fun remove(id: Long) = catching { keep(service.remove(id.toULong())) }
    override fun clearCompleted(): Result<Int> =
        catching { service.clearCompleted() }.map { keep(it); it.count().toInt() }

    override fun undoLastRemoval(): Result<Unit> {
        val removal = lastRemoval ?: return Result.success(Unit)
        // Rows come back through the diff stream. If saving fails the token is kept,
        // so Undo can be tried again.
        return catching { service.restore(removal) }.onSuccess {
            lastRemoval = null
            removal.destroy()
        }
    }

    /** Keeps only the most recent undo token; older ones are released. */
    private fun keep(removal: TodoRemoval) {
        lastRemoval?.destroy()
        lastRemoval = removal
    }

    // A uniffi async call: it suspends without blocking, so no dispatcher switch is needed.
    override suspend fun importSamples(count: Int): Result<Int> =
        catching { service.importSamples(count.toUInt()).toInt() }

    override fun close() {
        subscription.cancel()
        subscription.destroy()
        updates.close()
        lastRemoval?.destroy()
        scope.cancel()
        service.destroy()
    }

    private inline fun <T> catching(block: () -> T): Result<T> =
        try {
            Result.success(block())
        } catch (e: CancellationException) {
            throw e // never swallow coroutine cancellation
        } catch (e: TodoServiceException) {
            Result.failure(TodoException(e.toFailure()))
        } catch (e: Exception) {
            Result.failure(TodoException(TodoFailure.Unknown(e)))
        }
}

/** Applies one Rust `VectorDiff` (mirrored as [TodoListUpdate]). */
internal fun List<TodoItem>.applyUpdate(update: TodoListUpdate): List<TodoItem> = when (update) {
    is TodoListUpdate.Append -> this + update.values
    is TodoListUpdate.Clear -> emptyList()
    is TodoListUpdate.PushFront -> listOf(update.value) + this
    is TodoListUpdate.PushBack -> this + update.value
    is TodoListUpdate.PopFront -> drop(1)
    is TodoListUpdate.PopBack -> dropLast(1)
    is TodoListUpdate.Insert -> toMutableList().apply { add(update.index.toInt(), update.value) }
    is TodoListUpdate.Set -> toMutableList().apply { set(update.index.toInt(), update.value) }
    is TodoListUpdate.Remove -> toMutableList().apply { removeAt(update.index.toInt()) }
    is TodoListUpdate.Truncate -> take(update.length.toInt())
    is TodoListUpdate.Reset -> update.values
}

/**
 * Opens the list saved at [path] (a file in the app's data directory). If the file cannot be
 * read (corrupt, written by a newer version) it is left untouched and this launch runs in memory,
 * so nothing the user had is overwritten.
 */
fun openService(path: String, onError: (Exception) -> Unit = {}): TodoService =
    try {
        TodoService.open(path)
    } catch (e: TodoServiceException) {
        onError(e)
        TodoService()
    }

internal fun TodoItem.toTodo() = Todo(id = id.toLong(), title = title, done = done, important = important)

internal fun TodoServiceException.toFailure(): TodoFailure = when (this) {
    is TodoServiceException.EmptyTitle -> TodoFailure.EmptyTitle
    is TodoServiceException.TitleTooLong -> TodoFailure.TitleTooLong(max.toInt())
    is TodoServiceException.NotFound -> TodoFailure.NotFound
    is TodoServiceException.Storage -> TodoFailure.Storage(reason)
}
