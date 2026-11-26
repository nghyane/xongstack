package dev.starter.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.remember
import dev.starter.app.designsystem.AppTheme
import dev.starter.app.todolist.TodoListPresenter
import dev.starter.app.todolist.TodoListView

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val repository = (application as TodoApplication).todoRepository
        setContent {
            // Light/dark follow the system (AppTheme's default), as do the system bars.
            AppTheme {
                val presenter = remember { TodoListPresenter(repository) }
                TodoListView(state = presenter.present())
            }
        }
    }
}
