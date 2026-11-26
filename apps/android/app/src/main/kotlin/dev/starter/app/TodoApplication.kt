package dev.starter.app

import android.app.Application
import android.util.Log
import dev.starter.core.todo.RustTodoRepository
import dev.starter.core.todo.TodoRepository
import dev.starter.core.todo.openService

/** Poor man's DI container. Swap for Metro/Hilt when the app grows (Element X uses Metro). */
class TodoApplication : Application() {
    val todoRepository: TodoRepository by lazy {
        val path = filesDir.resolve("todos.json").path
        RustTodoRepository(openService(path) { Log.e("TodoApplication", "Cannot open $path", it) })
    }
}
