package dev.starter.app.todolist

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import dev.starter.app.designsystem.AppRadius
import dev.starter.app.designsystem.AppTheme
import dev.starter.core.todo.Todo
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

/** Stateless: renders [state] and forwards input to [TodoListState.eventSink]. Spec: spec/screens/todo-list.md */
@Composable
fun TodoListView(state: TodoListState, modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    LazyColumn(
        modifier = modifier.fillMaxSize().background(c.background).statusBarsPadding(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item { Header(state) }
        item { FilterBar(state) }
        item { Composer(state) }
        item { ListCard(state) }
    }
}

@Composable
private fun Header(state: TodoListState) {
    val c = AppTheme.colors
    val t = AppTheme.type
    val date = LocalDate.now().format(DateTimeFormatter.ofPattern("EEEE, d 'THÁNG' M", Locale("vi")))
    val progress by animateFloatAsState(state.progress, label = "progress")
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(date.uppercase(Locale("vi")), style = t.overline, color = c.textTertiary)
        Text(state.filter.title, style = t.display, color = c.textPrimary)
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                "${state.remainingCount} việc còn lại · ${state.doneCount} đã xong",
                style = t.callout.copy(fontWeight = t.body.fontWeight),
                color = c.textSecondary,
                modifier = Modifier.weight(1f),
            )
            Text("${(state.progress * 100).toInt()}%", style = t.callout, color = c.textPrimary)
        }
        Box(
            Modifier.padding(top = 6.dp).fillMaxWidth().height(6.dp).clip(CircleShape).background(c.border),
        ) {
            Box(Modifier.fillMaxWidth(progress).height(6.dp).clip(CircleShape).background(c.accent))
        }
    }
}

@Composable
private fun FilterBar(state: TodoListState) {
    val c = AppTheme.colors
    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        TodoFilter.entries.forEach { filter ->
            val selected = filter == state.filter
            val bg by animateColorAsState(if (selected) c.accentSoft else c.surface, label = "chip")
            Row(
                Modifier
                    .height(34.dp)
                    .clip(CircleShape)
                    .background(bg)
                    .border(1.dp, if (selected) Color.Transparent else c.border, CircleShape)
                    .clickable { state.eventSink(TodoListEvent.SelectFilter(filter)) }
                    .padding(horizontal = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(filter.title, style = AppTheme.type.callout, color = if (selected) c.accent else c.textSecondary)
                Text(
                    "${state.count(filter)}",
                    style = AppTheme.type.callout,
                    color = if (selected) c.accent else c.textTertiary,
                )
            }
        }
    }
}

@Composable
private fun Composer(state: TodoListState) {
    val c = AppTheme.colors
    val t = AppTheme.type
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(
            Modifier
                .fillMaxWidth()
                .height(56.dp)
                .clip(RoundedCornerShape(AppRadius.lg))
                .background(c.surface)
                .border(1.dp, if (state.errorMessage != null) c.danger else c.border, RoundedCornerShape(AppRadius.lg))
                .padding(start = 16.dp, end = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Icon(Icons.Filled.Add, contentDescription = null, tint = c.accent, modifier = Modifier.size(20.dp))
            Box(Modifier.weight(1f)) {
                if (state.newTitle.isEmpty()) {
                    Text("Thêm một việc cần làm…", style = t.body, color = c.textTertiary)
                }
                BasicTextField(
                    value = state.newTitle,
                    onValueChange = { state.eventSink(TodoListEvent.UpdateTitle(it)) },
                    textStyle = t.body.copy(color = c.textPrimary),
                    cursorBrush = SolidColor(c.accent),
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { state.eventSink(TodoListEvent.Add) }),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            Box(
                Modifier
                    .height(38.dp)
                    .clip(RoundedCornerShape(AppRadius.md))
                    .background(c.accent)
                    .clickable { state.eventSink(TodoListEvent.Add) }
                    .padding(horizontal = 16.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text("Thêm", style = t.callout, color = c.onAccent)
            }
        }
        state.errorMessage?.let { Text(it, style = t.caption, color = c.danger, modifier = Modifier.padding(start = 4.dp)) }
    }
}

@Composable
private fun ListCard(state: TodoListState) {
    val c = AppTheme.colors
    val t = AppTheme.type
    val shape = RoundedCornerShape(AppRadius.lg)
    Column(Modifier.fillMaxWidth().clip(shape).background(c.surface).border(1.dp, c.border, shape)) {
        if (state.visibleItems.isEmpty()) {
            EmptyState(state.filter)
        }
        state.visibleItems.forEachIndexed { index, todo ->
            if (index > 0) HorizontalDivider(color = c.border)
            TodoRow(todo, state.eventSink)
        }
        HorizontalDivider(color = c.border)
        Row(
            Modifier.fillMaxWidth().background(c.background.copy(alpha = 0.5f)).padding(start = 16.dp, end = 8.dp).height(44.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("${state.visibleItems.size} công việc", style = t.caption, color = c.textTertiary, modifier = Modifier.weight(1f))
            if (state.isImporting) {
                CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp, color = c.accent)
            } else {
                TextAction("Thêm việc mẫu") { state.eventSink(TodoListEvent.ImportSamples) }
            }
            if (state.doneCount > 0) {
                TextAction("Xoá việc đã xong", color = c.danger) { state.eventSink(TodoListEvent.ClearCompleted) }
            }
        }
    }
}

@Composable
private fun TodoRow(todo: Todo, eventSink: (TodoListEvent) -> Unit) {
    val c = AppTheme.colors
    Row(
        Modifier.fillMaxWidth().height(56.dp).clickable { eventSink(TodoListEvent.Toggle(todo.id)) }.padding(start = 16.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Checkbox(todo.done)
        Text(
            todo.title,
            style = AppTheme.type.body,
            color = if (todo.done) c.textTertiary else c.textPrimary,
            textDecoration = if (todo.done) TextDecoration.LineThrough else null,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        IconAction(Icons.Filled.Star, if (todo.important) "Bỏ gắn sao" else "Gắn sao", if (todo.important) c.star else c.borderStrong) {
            eventSink(TodoListEvent.ToggleImportant(todo.id))
        }
        IconAction(Icons.Outlined.Delete, "Xoá", c.textTertiary) { eventSink(TodoListEvent.Remove(todo.id)) }
    }
}

@Composable
private fun Checkbox(checked: Boolean) {
    val c = AppTheme.colors
    val bg by animateColorAsState(if (checked) c.success else Color.Transparent, label = "check")
    Box(
        Modifier.size(22.dp).clip(CircleShape).background(bg).border(2.dp, if (checked) Color.Transparent else c.borderStrong, CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        if (checked) Icon(Icons.Filled.Check, contentDescription = "Đã xong", tint = c.onAccent, modifier = Modifier.size(14.dp))
    }
}

@Composable
private fun IconAction(icon: androidx.compose.ui.graphics.vector.ImageVector, label: String, tint: Color, onClick: () -> Unit) {
    Box(Modifier.size(40.dp).clip(CircleShape).clickable(onClick = onClick), contentAlignment = Alignment.Center) {
        Icon(icon, contentDescription = label, tint = tint, modifier = Modifier.size(20.dp))
    }
}

@Composable
private fun TextAction(label: String, color: Color = AppTheme.colors.textSecondary, onClick: () -> Unit) {
    Text(
        label,
        style = AppTheme.type.callout,
        color = color,
        modifier = Modifier.clip(RoundedCornerShape(AppRadius.sm)).clickable(onClick = onClick).padding(horizontal = 8.dp, vertical = 6.dp),
    )
}

@Composable
private fun EmptyState(filter: TodoFilter) {
    val c = AppTheme.colors
    val (title, body) = when (filter) {
        TodoFilter.All -> "Chưa có công việc nào" to "Thêm việc đầu tiên ở ô phía trên."
        TodoFilter.Active -> "Không còn việc nào" to "Bạn đã hoàn thành tất cả. Tuyệt vời!"
        TodoFilter.Important -> "Chưa có việc quan trọng" to "Gắn sao cho một việc để thấy nó ở đây."
        TodoFilter.Completed -> "Chưa xong việc nào" to "Chạm vào vòng tròn khi bạn làm xong."
    }
    Column(Modifier.fillMaxWidth().padding(vertical = 40.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.size(48.dp).clip(CircleShape).background(c.accentSoft), contentAlignment = Alignment.Center) {
            Icon(Icons.Filled.Check, contentDescription = null, tint = c.accent)
        }
        Spacer(Modifier.height(12.dp))
        Text(title, style = AppTheme.type.title, color = c.textPrimary)
        Spacer(Modifier.height(4.dp))
        Text(body, style = AppTheme.type.callout, color = c.textSecondary)
    }
}

private val previewItems = listOf(
    Todo(1, "Đọc kiến trúc Element X", done = true),
    Todo(2, "Viết Rust core trước", done = false, important = true),
    Todo(3, "Hoàn thiện giao diện Android", done = false),
    Todo(4, "Đóng gói AAR cho Android", done = false, important = true),
)

@Preview(name = "Sáng", showBackground = true, heightDp = 760)
@Composable
private fun TodoListLightPreview() = AppTheme(darkTheme = false) {
    TodoListView(TodoListState(previewItems, TodoFilter.All, "", null, false) {})
}

@Preview(name = "Tối", showBackground = true, heightDp = 760)
@Composable
private fun TodoListDarkPreview() = AppTheme(darkTheme = true) {
    TodoListView(TodoListState(previewItems, TodoFilter.Important, "", null, false) {})
}
