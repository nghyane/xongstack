package dev.starter.app.todolist

import android.app.Application
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.starter.app.designsystem.AppTheme
import dev.starter.core.todo.Todo
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.ParameterizedRobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/**
 * Named, fixed states of the list screen, rendered on the JVM (Robolectric native graphics +
 * Roborazzi) in light and dark — the Android side of `apps/desktop/src/scenarios.rs` (same
 * names where the state matches). Record them into `target/snapshots-android/<name>-<light|dark>.png`:
 *   cd apps/android && ./gradlew :app:testDebugUnitTest --tests '*ScreenshotTest' -Proborazzi.test.record=true
 * then open the PNGs. Plain `testDebugUnitTest` renders them without writing files.
 *
 * Phone size 411×891dp at xhdpi: 1dp = 2px in the PNG (the 56dp text keyline is at x = 112).
 * The plain [Application] keeps the Rust library out: nothing here touches the FFI.
 */
@RunWith(ParameterizedRobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [36], qualifiers = "w411dp-h891dp-normal-long-notround-port-xhdpi-keyshidden-nonav", application = Application::class)
class TodoListScreenshotTest(private val scenario: Scenario, private val theme: String) {

    class Scenario(val name: String, val state: TodoListState) {
        override fun toString() = name
    }

    @get:Rule
    val compose = createComposeRule()

    @Test
    fun snapshot() {
        compose.setContent {
            AppTheme(darkTheme = theme == "dark") { TodoListView(scenario.state) }
        }
        compose.onRoot().captureRoboImage("../../../target/snapshots-android/${scenario.name}-$theme.png")
    }

    companion object {
        /** The data of the View's previews (desktop `seed_default`, Android copy): one starred, one done. */
        private val items = listOf(
            Todo(1, "Viết Rust core trước", done = false, important = true),
            Todo(2, "Hoàn thiện giao diện Android", done = false),
            Todo(3, "Đóng gói AAR cho Android", done = false),
            Todo(4, "Đọc kiến trúc Element X", done = true),
        )

        private fun state(items: List<Todo>, filter: TodoFilter = TodoFilter.All) =
            TodoListState(items, filter, newTitle = "", errorMessage = null, isImporting = false, eventSink = {})

        val scenarios = listOf(
            Scenario("default", state(items)),
            Scenario("empty", state(emptyList())),
            // Desktop `long-titles`: a starred title too long for two lines.
            Scenario(
                "long-titles",
                state(
                    items + Todo(
                        5,
                        "Một tiêu đề rất dài để kiểm tra việc cắt chữ bằng dấu ba chấm khi vượt quá chiều rộng của cột danh sách công việc",
                        done = false,
                        important = true,
                    ),
                ),
            ),
            // "Đang làm" emptied by finishing everything: the empty state celebrates.
            Scenario("filter-active-empty", state(items.map { it.copy(done = true) }, TodoFilter.Active)),
            // Desktop `error`: Add with an empty composer.
            Scenario("error", state(items).copy(errorMessage = "Hãy nhập nội dung công việc.")),
            // Desktop `rename`: the second row is edited in place.
            Scenario("rename", state(items).copy(editingId = 2, editTitle = "Hoàn thiện giao diện Android")),
            // The View's "Sửa tên · lỗi" preview: emptied title, error under the row.
            Scenario(
                "rename-error",
                state(items).copy(editingId = 2, editTitle = "", editError = "Hãy nhập nội dung công việc."),
            ),
        )

        @JvmStatic
        @ParameterizedRobolectricTestRunner.Parameters(name = "{0}-{1}")
        fun parameters(): List<Array<Any>> =
            scenarios.flatMap { s -> listOf("light", "dark").map { arrayOf<Any>(s, it) } }
    }
}
