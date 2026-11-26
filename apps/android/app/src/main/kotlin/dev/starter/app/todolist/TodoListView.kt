package dev.starter.app.todolist

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.KeyboardArrowRight
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.ui.draw.scale
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.foundation.layout.navigationBarsPadding
import dev.starter.app.designsystem.AppMotion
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
import androidx.compose.foundation.lazy.LazyItemScope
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
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.focus.onFocusChanged
import dev.starter.app.BuildConfig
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
import androidx.compose.ui.unit.sp
import dev.starter.app.designsystem.AppRadius
import dev.starter.app.designsystem.AppTheme
import dev.starter.app.designsystem.Backdrop
import dev.starter.app.designsystem.HairlineDivider
import dev.starter.app.designsystem.AppSurface
import dev.starter.app.designsystem.ghost
import dev.starter.app.designsystem.primary
import dev.starter.app.designsystem.surface
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.lerp
import dev.starter.core.todo.Todo
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

/** Stateless: renders [state] and forwards input to [TodoListState.eventSink]. Spec: spec/screens/todo-list.md */
@Composable
fun TodoListView(state: TodoListState, modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    Box(modifier.fillMaxSize()) {
        Backdrop()
        LazyColumn(
            modifier = Modifier.fillMaxSize().statusBarsPadding(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 20.dp, bottom = 96.dp),
        ) {
            item(key = "header") { Header(state) }
            item(key = "filters") { Spacer(Modifier.height(16.dp)); FilterBar(state) }
            item(key = "composer") { Spacer(Modifier.height(16.dp)); Composer(state); Spacer(Modifier.height(16.dp)) }

            if (state.visibleItems.isEmpty()) {
                item(key = "empty") { CardSection(top = true, bottom = true) { EmptyState(state.filter) } }
            }
            val open = state.openItems
            items(open, key = { it.id }) { todo ->
                CardSection(
                    top = todo == open.first(),
                    bottom = todo == open.last() && state.completedItems.isEmpty(),
                    modifier = Modifier.animateRow(this),
                ) { SwipeRow(todo, divider = todo != open.first(), eventSink = state.eventSink) }
            }
            if (state.completedItems.isNotEmpty()) {
                item(key = "completed-header") {
                    CardSection(top = open.isEmpty(), bottom = !state.showCompleted, modifier = Modifier.animateRow(this)) {
                        CompletedHeader(state)
                    }
                }
                if (state.showCompleted) {
                    val done = state.completedItems
                    items(done, key = { it.id }) { todo ->
                        CardSection(top = false, bottom = todo == done.last(), modifier = Modifier.animateRow(this)) {
                            SwipeRow(todo, divider = true, eventSink = state.eventSink)
                        }
                    }
                }
            }
            item(key = "footer") { Footer(state) }
        }
        Toast(state, Modifier.align(Alignment.BottomCenter))
    }
}


/** Row placement / fade in / fade out, or nothing when the user reduced motion. */
@Composable
private fun Modifier.animateRow(scope: LazyItemScope): Modifier = with(scope) {
    if (AppTheme.reduceMotion) {
        this@animateRow
    } else {
        this@animateRow.animateItem(
            fadeInSpec = tween(AppMotion.SLOW),
            placementSpec = spring(stiffness = Spring.StiffnessMediumLow),
            fadeOutSpec = tween(AppMotion.BASE),
        )
    }
}

/**
 * One surface split across lazy items (so each row can animate on its own). Each slice
 * draws its part of the card's single 1dp stroke: top slice = top edge + sides,
 * middle slices = sides, bottom slice = sides + bottom edge. The stroke runs
 * strokeTop (top) → strokeBottom (bottom) like the reference. No shadows.
 */
@Composable
private fun CardSection(top: Boolean, bottom: Boolean, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val c = AppTheme.colors
    val r = AppRadius.lg
    val shape = RoundedCornerShape(topStart = if (top) r else 0.dp, topEnd = if (top) r else 0.dp, bottomStart = if (bottom) r else 0.dp, bottomEnd = if (bottom) r else 0.dp)
    val mid = lerp(c.strokeTop, c.strokeBottom, 0.5f)
    val brush = Brush.verticalGradient(listOf(if (top) c.strokeTop else mid, if (bottom) c.strokeBottom else mid))
    Box(
        modifier
            .fillMaxWidth()
            .clip(shape)
            .background(c.raisedFill)
            .drawWithContent {
                drawContent()
                val w = AppSurface.strokeWidth.toPx()
                // Extend the outline past open edges so only the visible edges are stroked.
                val extendTop = if (top) 0f else w * 2
                val extendBottom = if (bottom) 0f else w * 2
                val outline = shape.createOutline(Size(size.width, size.height + extendTop + extendBottom), layoutDirection, this)
                clipRect {
                    translate(top = -extendTop) {
                        drawOutline(outline, brush, style = Stroke(width = w * 2)) // half is clipped by the shape
                    }
                }
            },
    ) { content() }
}

@Composable
private fun Header(state: TodoListState) {
    val c = AppTheme.colors
    val t = AppTheme.type
    val date = LocalDate.now().format(DateTimeFormatter.ofPattern("EEEE, d 'THÁNG' M", Locale("vi")))
    // Spec: progress tweens (slow) but never animates under reduced motion.
    val progress by animateFloatAsState(
        state.progress,
        animationSpec = if (AppTheme.reduceMotion) tween(0) else tween(AppMotion.SLOW),
        label = "progress",
    )
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(date.uppercase(Locale("vi")), style = t.overline, color = c.textSecondary)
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
        Box(Modifier.padding(top = 6.dp).fillMaxWidth().height(6.dp).clip(CircleShape).background(c.hairline)) {
            Box(Modifier.fillMaxWidth(progress).height(4.dp).clip(CircleShape).background(c.textPrimary))
        }
    }
}

@Composable
private fun FilterBar(state: TodoListState) {
    val c = AppTheme.colors
    // As in the reference: chips are ghosts (hairline); the selected one is a surface.
    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        TodoFilter.entries.forEach { filter ->
            val selected = filter == state.filter
            Row(
                Modifier
                    .height(38.dp)
                    .then(if (selected) Modifier.surface(CircleShape) else Modifier.ghost(CircleShape))
                    .clip(CircleShape)
                    .clickable { state.eventSink(TodoListEvent.SelectFilter(filter)) }
                    .padding(horizontal = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(filter.title, style = AppTheme.type.callout, color = if (selected) c.textPrimary else c.control)
                Text("${state.count(filter)}", style = AppTheme.type.callout, color = c.textSecondary)
            }
        }
    }
}

@Composable
private fun Composer(state: TodoListState) {
    val c = AppTheme.colors
    val t = AppTheme.type
    var focused by remember { mutableStateOf(false) }
    val empty = state.newTitle.isBlank()
    val border = when {
        state.errorMessage != null -> c.accent
        focused -> c.control
        else -> c.hairline
    }
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(
            Modifier
                .fillMaxWidth()
                .height(58.dp)
                // Focus/error = the 1dp stroke becomes accent/danger; nothing else changes.
                .surface(CircleShape, focus = if (focused || state.errorMessage != null) border else null)
                .padding(start = 20.dp, end = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Icon(Icons.Filled.Add, contentDescription = null, tint = c.control, modifier = Modifier.size(20.dp))
            Box(Modifier.weight(1f)) {
                if (state.newTitle.isEmpty()) {
                    Text("Thêm một việc cần làm…", style = t.body, color = c.textTertiary)
                }
                BasicTextField(
                    value = state.newTitle,
                    onValueChange = { state.eventSink(TodoListEvent.UpdateTitle(it)) },
                    textStyle = t.body.copy(color = c.textPrimary),
                    cursorBrush = SolidColor(c.textPrimary),
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { state.eventSink(TodoListEvent.Add) }),
                    modifier = Modifier.fillMaxWidth().onFocusChanged { focused = it.isFocused },
                )
            }
            Box(
                Modifier
                    .height(44.dp)
                    .primary(CircleShape, enabled = !empty)
                    .clickable(enabled = !empty) { state.eventSink(TodoListEvent.Add) }
                    .padding(horizontal = 16.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text("Thêm", style = t.callout, color = if (empty) c.textTertiary else c.onPrimary)
            }
        }
        AnimatedVisibility(state.errorMessage != null, enter = fadeIn(tween(AppMotion.FAST)), exit = fadeOut(tween(AppMotion.FAST))) {
            Text(state.errorMessage.orEmpty(), style = t.caption, color = c.accent, modifier = Modifier.padding(start = 4.dp))
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SwipeRow(todo: Todo, divider: Boolean, eventSink: (TodoListEvent) -> Unit) {
    val c = AppTheme.colors
    val dismiss = rememberSwipeToDismissBoxState(
        confirmValueChange = {
            if (it == SwipeToDismissBoxValue.EndToStart) eventSink(TodoListEvent.Remove(todo.id))
            it == SwipeToDismissBoxValue.EndToStart
        },
    )
    SwipeToDismissBox(
        state = dismiss,
        enableDismissFromStartToEnd = false,
        backgroundContent = {
            Box(Modifier.fillMaxSize().background(c.hover).padding(end = 20.dp), contentAlignment = Alignment.CenterEnd) {
                Icon(Icons.Outlined.Delete, contentDescription = "Xoá", tint = c.textPrimary)
            }
        },
    ) {
        Column(Modifier.background(c.raisedFill)) {
            if (divider) HairlineDivider(inset = 52.dp) // 8 padding + 44 checkbox target: text column
            TodoRow(todo, eventSink)
        }
    }
}

@Composable
private fun TodoRow(todo: Todo, eventSink: (TodoListEvent) -> Unit) {
    val c = AppTheme.colors
    val haptics = LocalHapticFeedback.current
    val textColor by animateColorAsState(if (todo.done) c.textSecondary else c.textPrimary, tween(AppMotion.BASE), label = "title")
    // Row tap does nothing destructive; only the checkbox toggles (avoids accidental completes).
    Row(
        Modifier.fillMaxWidth().height(56.dp).padding(start = 8.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Box(
            Modifier.size(44.dp).clip(CircleShape).clickable {
                if (!todo.done) haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                eventSink(TodoListEvent.Toggle(todo.id))
            },
            contentAlignment = Alignment.Center,
        ) { Checkbox(todo.done) }
        Text(
            todo.title,
            style = AppTheme.type.body,
            color = textColor,
            textDecoration = if (todo.done) TextDecoration.LineThrough else null,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        val starScale by animateFloatAsState(
            if (todo.important) 1f else 0.9f,
            if (AppTheme.reduceMotion) tween(0) else spring(dampingRatio = Spring.DampingRatioMediumBouncy),
            label = "star",
        )
        IconAction(
            Icons.Filled.Star,
            if (todo.important) "Bỏ gắn sao" else "Gắn sao",
            if (todo.important) c.accent else c.control,
            Modifier.scale(starScale),
        ) { eventSink(TodoListEvent.ToggleImportant(todo.id)) }
    }
}

@Composable
private fun Checkbox(checked: Boolean) {
    val c = AppTheme.colors
    val reduce = AppTheme.reduceMotion
    val bg by animateColorAsState(if (checked) c.textPrimary else Color.Transparent, tween(AppMotion.BASE), label = "check")
    val checkScale by animateFloatAsState(
        if (checked) 1f else 0.4f,
        if (reduce) tween(0) else spring(dampingRatio = Spring.DampingRatioMediumBouncy, stiffness = Spring.StiffnessMedium),
        label = "checkScale",
    )
    Box(
        Modifier.size(22.dp).clip(CircleShape).background(bg).border(AppSurface.strokeWidth, if (checked) Color.Transparent else c.control, CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        if (checked) {
            Icon(Icons.Filled.Check, contentDescription = "Đã xong", tint = c.onPrimary, modifier = Modifier.size(14.dp).scale(checkScale))
        }
    }
}

@Composable
private fun CompletedHeader(state: TodoListState) {
    val c = AppTheme.colors
    Column {
        if (state.openItems.isNotEmpty()) HairlineDivider(inset = 16.dp)
        Row(
            Modifier
                .fillMaxWidth()
                .height(44.dp)
                .clickable { state.eventSink(TodoListEvent.ToggleCompletedGroup) }
                .padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Icon(
                if (state.showCompleted) Icons.Filled.KeyboardArrowDown else Icons.Filled.KeyboardArrowRight,
                contentDescription = if (state.showCompleted) "Thu gọn" else "Mở rộng",
                tint = c.control,
                modifier = Modifier.size(18.dp),
            )
            Text("ĐÃ XONG · ${state.completedItems.size}", style = AppTheme.type.overline, color = c.textSecondary)
        }
    }
}

@Composable
private fun Footer(state: TodoListState) {
    val c = AppTheme.colors
    Row(
        Modifier.fillMaxWidth().padding(top = 8.dp).height(44.dp).padding(start = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text("${state.visibleItems.size} công việc", style = AppTheme.type.caption, color = c.textSecondary, modifier = Modifier.weight(1f))
        if (state.isImporting) {
            CircularProgressIndicator(Modifier.size(16.dp), strokeWidth = 2.dp, color = c.control)
        } else if (BuildConfig.DEBUG) {
            TextAction("Thêm việc mẫu") { state.eventSink(TodoListEvent.ImportSamples) } // developer affordance
        }
        if (state.doneCount > 0) {
            TextAction("Xoá việc đã xong", color = c.textSecondary) { state.eventSink(TodoListEvent.ClearCompleted) }
        }
    }
}

@Composable
private fun Toast(state: TodoListState, modifier: Modifier = Modifier) {
    val c = AppTheme.colors
    val reduce = AppTheme.reduceMotion
    AnimatedVisibility(
        visible = state.toast != null,
        modifier = modifier.navigationBarsPadding().padding(16.dp),
        enter = fadeIn(tween(AppMotion.BASE)) + if (reduce) fadeIn(tween(0)) else slideInVertically(tween(AppMotion.BASE)) { it / 2 },
        exit = fadeOut(tween(AppMotion.FAST)) + if (reduce) fadeOut(tween(0)) else slideOutVertically(tween(AppMotion.FAST)) { it / 2 },
    ) {
        val toast = state.toast ?: return@AnimatedVisibility
        Row(
            Modifier
                .surface(CircleShape)
                .padding(start = 18.dp, end = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(toast.message, style = AppTheme.type.callout, color = c.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
            if (toast.canUndo) {
                TextAction("Hoàn tác", color = c.textPrimary) { state.eventSink(TodoListEvent.Undo) }
            }
        }
    }
}

@Composable
private fun IconAction(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    tint: Color,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    Box(modifier.size(44.dp).clip(CircleShape).clickable(onClick = onClick), contentAlignment = Alignment.Center) {
        Icon(icon, contentDescription = label, tint = tint, modifier = Modifier.size(20.dp))
    }
}

@Composable
private fun TextAction(label: String, color: Color = AppTheme.colors.textSecondary, onClick: () -> Unit) {
    Text(
        label,
        style = AppTheme.type.callout,
        color = color,
        modifier = Modifier.clip(RoundedCornerShape(AppRadius.sm)).clickable(onClick = onClick).padding(horizontal = 10.dp, vertical = 12.dp),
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
        Box(Modifier.size(48.dp).ghost(CircleShape), contentAlignment = Alignment.Center) {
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

@Preview(name = "Danh sách", showBackground = true, backgroundColor = 0xFF000000, heightDp = 760)
@Composable
private fun TodoListPreview() = AppTheme {
    TodoListView(TodoListState(previewItems, TodoFilter.All, "", null, false) {})
}

@Preview(name = "Quan trọng · toast", showBackground = true, backgroundColor = 0xFF000000, heightDp = 760)
@Composable
private fun TodoListToastPreview() = AppTheme {
    TodoListView(
        TodoListState(previewItems, TodoFilter.Important, "", null, false, toast = TodoToast(1, "Đã xoá “Viết test”", true)) {},
    )
}
