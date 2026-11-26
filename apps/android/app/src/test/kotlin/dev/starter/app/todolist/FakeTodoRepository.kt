package dev.starter.app.todolist

import dev.starter.core.todo.Todo
import dev.starter.core.todo.TodoException
import dev.starter.core.todo.TodoFailure
import dev.starter.core.todo.TodoRepository
import kotlinx.coroutines.flow.MutableStateFlow

/**
 * In-memory fake (Element X prefers fakes over mocking libraries). No Rust needed.
 * [failSaves]: every change fails like a full disk and changes nothing (as the core does).
 */
class FakeTodoRepository(
    initial: List<Todo> = emptyList(),
    override val openFailed: Boolean = false,
) : TodoRepository {
    override val items = MutableStateFlow(initial)
    private var nextId = 100L
    var failSaves = false
    var removeCalls = 0
        private set

    private inline fun <T> saving(change: () -> Result<T>): Result<T> =
        if (failSaves) Result.failure(TodoException(TodoFailure.Storage("disk full"))) else change()

    override fun add(title: String): Result<Todo> {
        if (title.isBlank()) return Result.failure(TodoException(TodoFailure.EmptyTitle))
        val todo = Todo(nextId++, title.trim(), done = false)
        items.value += todo
        return Result.success(todo)
    }

    override fun toggle(id: Long): Result<Todo> = saving {
        val todo = items.value.find { it.id == id } ?: return Result.failure(TodoException(TodoFailure.NotFound))
        val toggled = todo.copy(done = !todo.done)
        items.value = items.value.map { if (it.id == id) toggled else it }
        Result.success(toggled)
    }

    override fun toggleImportant(id: Long): Result<Todo> = saving {
        val todo = items.value.find { it.id == id } ?: return@saving Result.failure(TodoException(TodoFailure.NotFound))
        val toggled = todo.copy(important = !todo.important)
        items.value = items.value.map { if (it.id == id) toggled else it }
        Result.success(toggled)
    }

    override fun rename(id: Long, title: String): Result<Todo> {
        if (title.isBlank()) return Result.failure(TodoException(TodoFailure.EmptyTitle))
        val todo = items.value.find { it.id == id } ?: return Result.failure(TodoException(TodoFailure.NotFound))
        val renamed = todo.copy(title = title.trim())
        items.value = items.value.map { if (it.id == id) renamed else it }
        return Result.success(renamed)
    }

    private var lastRemoval: List<IndexedValue<Todo>> = emptyList()

    override fun remove(id: Long): Result<Unit> = saving {
        removeCalls++
        val index = items.value.indexOfFirst { it.id == id }
        if (index < 0) return@saving Result.failure(TodoException(TodoFailure.NotFound))
        lastRemoval = listOf(IndexedValue(index, items.value[index]))
        items.value = items.value.filterNot { it.id == id }
        Result.success(Unit)
    }

    override fun clearCompleted(): Result<Int> = saving {
        lastRemoval = items.value.withIndex().filter { it.value.done }
        items.value = items.value.filterNot { it.done }
        Result.success(lastRemoval.size)
    }

    override fun undoLastRemoval(): Result<Unit> = saving {
        val list = items.value.toMutableList()
        lastRemoval.forEach { (index, todo) -> list.add(index.coerceAtMost(list.size), todo) }
        items.value = list
        lastRemoval = emptyList()
        Result.success(Unit)
    }

    override suspend fun importSamples(count: Int): Result<Int> {
        repeat(count) { add("Sample task ${it + 1}") }
        return Result.success(count)
    }

    override fun close() = Unit
}
