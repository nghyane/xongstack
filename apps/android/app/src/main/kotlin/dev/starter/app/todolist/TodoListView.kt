package dev.starter.app.todolist

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import dev.starter.core.todo.Todo

/** Stateless: renders [state] and forwards user input to [TodoListState.eventSink]. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TodoListView(state: TodoListState, modifier: Modifier = Modifier) {
    Scaffold(
        modifier = modifier,
        topBar = {
            TopAppBar(
                title = { Text("Todos") },
                actions = {
                    TextButton(onClick = { state.eventSink(TodoListEvent.ClearCompleted) }) { Text("Clear completed") }
                    if (state.isImporting) {
                        CircularProgressIndicator(Modifier.padding(12.dp))
                    } else {
                        TextButton(onClick = { state.eventSink(TodoListEvent.ImportSamples) }) { Text("Import") }
                    }
                },
            )
        },
    ) { padding ->
        LazyColumn(Modifier.fillMaxSize().padding(padding)) {
            item {
                Row(
                    Modifier.fillMaxWidth().padding(16.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    OutlinedTextField(
                        value = state.newTitle,
                        onValueChange = { state.eventSink(TodoListEvent.UpdateTitle(it)) },
                        placeholder = { Text("What needs to be done?") },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(onDone = { state.eventSink(TodoListEvent.Add) }),
                        modifier = Modifier.weight(1f),
                    )
                    Button(onClick = { state.eventSink(TodoListEvent.Add) }) { Text("Add") }
                }
                state.errorMessage?.let {
                    Text(it, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(horizontal = 16.dp))
                }
            }
            if (state.items.isEmpty()) {
                item { Text("Nothing to do 🎉", Modifier.padding(16.dp)) }
            }
            items(state.items, key = { it.id }) { todo ->
                ListItem(
                    leadingContent = {
                        Checkbox(checked = todo.done, onCheckedChange = { state.eventSink(TodoListEvent.Toggle(todo.id)) })
                    },
                    headlineContent = {
                        Text(todo.title, textDecoration = if (todo.done) TextDecoration.LineThrough else null)
                    },
                    trailingContent = {
                        IconButton(onClick = { state.eventSink(TodoListEvent.Remove(todo.id)) }) {
                            Icon(Icons.Default.Delete, contentDescription = "Delete")
                        }
                    },
                )
            }
            item {
                Text(
                    "${state.remainingCount} remaining",
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(16.dp),
                )
            }
        }
    }
}

@Preview(showBackground = true)
@Composable
private fun TodoListViewPreview() = MaterialTheme {
    TodoListView(
        TodoListState(
            items = listOf(
                Todo(1, "Read Element X architecture", done = true),
                Todo(2, "Write the core first", done = false),
                Todo(3, "Ship Android", done = false),
            ),
            newTitle = "",
            errorMessage = null,
            isImporting = false,
            eventSink = {},
        ),
    )
}
