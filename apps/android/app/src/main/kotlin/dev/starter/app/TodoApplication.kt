package dev.starter.app

import android.app.Application
import dev.starter.core.todo.RustTodoRepository
import dev.starter.core.todo.TodoRepository

/** Poor man's DI container. Swap for Metro/Hilt when the app grows (Element X uses Metro). */
class TodoApplication : Application() {
    val todoRepository: TodoRepository by lazy { RustTodoRepository() }
}
