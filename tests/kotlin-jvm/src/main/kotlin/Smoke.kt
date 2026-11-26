import dev.starter.core.todo.RustTodoRepository
import dev.starter.core.todo.TodoException
import dev.starter.core.todo.TodoFailure
import dev.starter.core.todo.openService
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout

fun main() = runBlocking {
    val repo = RustTodoRepository()
    repo.add("from kotlin").getOrThrow()
    val err = repo.add("  ").exceptionOrNull() as TodoException
    check(err.failure == TodoFailure.EmptyTitle)
    check(repo.importSamples(2).getOrThrow() == 2)
    val items = withTimeout(2000) { repo.items.first { it.size == 3 } }
    val toggled = repo.toggle(items[0].id).getOrThrow()
    withTimeout(2000) { repo.items.first { it[0].done } }
    check(toggled.done)
    check(repo.clearCompleted() == 1)
    withTimeout(2000) { repo.items.first { it.size == 2 } }
    repo.undoLastRemoval()
    withTimeout(2000) { repo.items.first { it.size == 3 && it[0].done } }
    val renamed = repo.rename(items[2].id, "  renamed  ").getOrThrow()
    check(renamed.title == "renamed")
    withTimeout(2000) { repo.items.first { it.any { t -> t.id == items[2].id && t.title == "renamed" } } }
    val renameErr = repo.rename(items[2].id, " ").exceptionOrNull() as TodoException
    check(renameErr.failure == TodoFailure.EmptyTitle)
    repo.remove(items[1].id).getOrThrow()
    withTimeout(2000) { repo.items.first { it.size == 2 } }
    repo.close()

    // Persistence through the same wrapper the app uses.
    val dir = kotlin.io.path.createTempDirectory("kotlin-smoke").toFile()
    val path = dir.resolve("todos.json").path
    RustTodoRepository(openService(path)).apply { add("Mua sữa").getOrThrow(); close() }
    val reopened = RustTodoRepository(openService(path))
    withTimeout(2000) { reopened.items.first { it.map { t -> t.title } == listOf("Mua sữa") } }
    reopened.close()
    dir.resolve("todos.json").writeText("garbage")
    var reported = false
    openService(path) { reported = true }.destroy()
    check(reported) { "a broken file must be reported, not wiped" }
    check(dir.resolve("todos.json").readText() == "garbage")
    dir.deleteRecursively()

    println("kotlin smoke OK: ${items.map { it.title }}")
}
