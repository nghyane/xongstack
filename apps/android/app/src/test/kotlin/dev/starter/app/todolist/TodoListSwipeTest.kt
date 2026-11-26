package dev.starter.app.todolist

import android.app.Application
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import dev.starter.app.designsystem.AppTheme
import dev.starter.core.todo.Todo
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Swipe-to-delete through the real View + Presenter (Robolectric, no emulator). */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [36], qualifiers = "w411dp-h891dp-xhdpi", application = Application::class)
class TodoListSwipeTest {
    @get:Rule
    val compose = createComposeRule()

    private fun show(repo: FakeTodoRepository) {
        val presenter = TodoListPresenter(repo)
        compose.setContent { AppTheme(darkTheme = false) { TodoListView(presenter.present()) } }
    }

    /** Regression: the swipe state was saveable, so the restored row came back "dismissed" and deleted itself again. */
    @Test
    fun `undo after a swipe brings the row back for good`() {
        val repo = FakeTodoRepository(listOf(Todo(1, "alpha", false), Todo(2, "beta", false)))
        show(repo)
        compose.onNodeWithText("alpha").performTouchInput { swipeLeft() }
        compose.waitForIdle()
        compose.onNodeWithText("Hoàn tác").performClick()
        compose.waitForIdle()
        compose.mainClock.advanceTimeBy(2_000)
        compose.waitForIdle()
        assertEquals(listOf("alpha", "beta"), repo.items.value.map { it.title })
        assertEquals(1, repo.removeCalls)
        compose.onNodeWithText("alpha").assertIsDisplayed()
    }

    @Test
    fun `a swipe that could not be saved leaves the row in place and says so`() {
        val repo = FakeTodoRepository(listOf(Todo(1, "alpha", false)))
        repo.failSaves = true
        show(repo)
        compose.onNodeWithText("alpha").performTouchInput { swipeLeft() }
        compose.waitForIdle()
        compose.mainClock.advanceTimeBy(2_000)
        compose.waitForIdle()
        compose.onNodeWithText("alpha").assertIsDisplayed()
        compose.onNodeWithText(TodoListPresenter.STORAGE_ERROR).assertIsDisplayed()
    }
}
