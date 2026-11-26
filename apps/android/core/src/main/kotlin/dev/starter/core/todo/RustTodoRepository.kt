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
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.buffer
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Wraps the Rust `TodoService` (Element X: `RustMatrixClient`).
 * - Pass `TodoService.open(path)` to keep the list between launches (see [openService]);
 *   the default in-memory service is for tests and previews.
 * - FFI calls run on [ioDispatcher] and are wrapped in [Result].
 * - Rust listener -> [callbackFlow] -> diffs applied to a [StateFlow].
 * - [close] cancels subscriptions and destroys the native object.
 */
class RustTodoRepository(
    private val service: TodoService = TodoService(),
    private val ioDispatcher: CoroutineDispatcher = Dispatchers.IO,
) : TodoRepository {
    private val scope = CoroutineScope(SupervisorJob() + ioDispatcher)
    private var lastRemoval: TodoRemoval? = null
    private val _items = MutableStateFlow<List<Todo>>(emptyList())
    override val items: StateFlow<List<Todo>> = _items.asStateFlow()

    init {
        scope.launch {
            var mirror = emptyList<TodoItem>()
            service.updatesFlow().collect { batch ->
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
    /** A failed save removes nothing (the core saves before it changes the list), so 0 is accurate. */
    override fun clearCompleted(): Int =
        catching { service.clearCompleted() }.map { keep(it); it.count().toInt() }.getOrDefault(0)

    override fun undoLastRemoval() {
        val removal = lastRemoval ?: return
        // Rows come back through the diff stream. If saving fails the token is kept,
        // so Undo can be tried again.
        catching { service.restore(removal) }.onSuccess {
            lastRemoval = null
            removal.destroy()
        }
    }

    /** Keeps only the most recent undo token; older ones are released. */
    private fun keep(removal: TodoRemoval) {
        lastRemoval?.destroy()
        lastRemoval = removal
    }

    override suspend fun importSamples(count: Int): Result<Int> = withContext(ioDispatcher) {
        catching { service.importSamples(count.toUInt()).toInt() }
    }

    override fun close() {
        lastRemoval?.destroy()
        scope.cancel()
        service.destroy()
    }

    private inline fun <T> catching(block: () -> T): Result<T> =
        try {
            Result.success(block())
        } catch (e: TodoServiceException) {
            Result.failure(TodoException(e.toFailure()))
        } catch (e: Exception) {
            Result.failure(TodoException(TodoFailure.Unknown(e)))
        }
}

/** Rust listener -> Flow. The TaskHandle is cancelled and destroyed when collection stops. */
internal fun TodoService.updatesFlow(): Flow<List<TodoListUpdate>> = callbackFlow {
    val handle: TaskHandle = subscribe(object : TodoListListener {
        override fun onUpdate(updates: List<TodoListUpdate>) {
            trySend(updates)
        }
    })
    awaitClose {
        handle.cancel()
        handle.destroy()
    }
}.buffer(Channel.UNLIMITED)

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
    is TodoServiceException.Storage -> TodoFailure.Unknown(this)
}
