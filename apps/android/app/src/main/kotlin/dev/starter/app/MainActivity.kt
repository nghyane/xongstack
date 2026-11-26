package dev.starter.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.remember
import dev.starter.app.todolist.TodoListPresenter
import dev.starter.app.todolist.TodoListView

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val repository = (application as TodoApplication).todoRepository
        setContent {
            MaterialTheme {
                val presenter = remember { TodoListPresenter(repository) }
                TodoListView(state = presenter.present())
            }
        }
    }
}
