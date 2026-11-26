import dev.starter.core.todo.RustTodoRepository
import dev.starter.core.todo.TodoException
import dev.starter.core.todo.TodoFailure
import dev.starter.core.todo.openService
import dev.starter.core.todo.Todo
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull

/** Waits for the list to match; a timeout names the step and shows the last list seen. */
suspend fun StateFlow<List<Todo>>.await(step: String, ok: (List<Todo>) -> Boolean): List<Todo> =
    withTimeoutOrNull(2000) { first(ok) } ?: error("$step: timed out, list is ${value.map { it.title to it.done }}")

fun main() = runBlocking {
    val repo = RustTodoRepository()
    repo.add("from kotlin").getOrThrow()
    val err = repo.add("  ").exceptionOrNull() as TodoException
    check(err.failure == TodoFailure.EmptyTitle)
    check(repo.importSamples(2).getOrThrow() == 2)
    val items = repo.items.await("import") { it.size == 3 }
    val toggled = repo.toggle(items[0].id).getOrThrow()
    repo.items.await("toggle") { it[0].done }
    check(toggled.done)
    check(repo.clearCompleted().getOrThrow() == 1)
    repo.items.await("clear") { it.size == 2 }
    repo.undoLastRemoval().getOrThrow()
    repo.items.await("undo") { it.size == 3 && it[0].done }
    val renamed = repo.rename(items[2].id, "  renamed  ").getOrThrow()
    check(renamed.title == "renamed")
    repo.items.await("rename") { it.any { t -> t.id == items[2].id && t.title == "renamed" } }
    val renameErr = repo.rename(items[2].id, " ").exceptionOrNull() as TodoException
    check(renameErr.failure == TodoFailure.EmptyTitle)
    repo.remove(items[1].id).getOrThrow()
    repo.items.await("remove") { it.size == 2 }
    repo.close()

    // Persistence through the same wrapper the app uses.
    val dir = kotlin.io.path.createTempDirectory("kotlin-smoke").toFile()
    val path = dir.resolve("todos.json").path
    val mustOpen = { e: Exception -> error("cannot open $path: $e") }
    RustTodoRepository(openService(path, mustOpen)).apply { add("Mua sữa").getOrThrow(); close() }
    val reopened = RustTodoRepository(openService(path, mustOpen))
    reopened.items.await("reopen") { it.map { t -> t.title } == listOf("Mua sữa") }
    reopened.close()
    dir.resolve("todos.json").writeText("garbage")
    var reported = false
    openService(path) { reported = true }.destroy()
    check(reported) { "a broken file must be reported, not wiped" }
    check(dir.resolve("todos.json").readText() == "garbage")
    dir.deleteRecursively()

    println("kotlin smoke OK: ${items.map { it.title }}")
}
