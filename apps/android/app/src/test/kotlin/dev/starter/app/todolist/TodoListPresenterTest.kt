package dev.starter.app.todolist

import app.cash.molecule.RecompositionMode
import app.cash.molecule.moleculeFlow
import app.cash.turbine.test
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

class TodoListPresenterTest {
    @Test
    fun `add clears the title and shows the new item`() = runTest {
        val presenter = TodoListPresenter(FakeTodoRepository())
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.UpdateTitle("Buy milk"))
            awaitItem().eventSink(TodoListEvent.Add)
            val state = expectMostRecentItem()
            assertEquals(listOf("Buy milk"), state.items.map { it.title })
            assertEquals("", state.newTitle)
            assertNull(state.errorMessage)
        }
    }

    @Test
    fun `important filter shows starred items only`() = runTest {
        val repo = FakeTodoRepository()
        val first = repo.add("a").getOrThrow()
        repo.add("b")
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.ToggleImportant(first.id))
            awaitItem().eventSink(TodoListEvent.SelectFilter(TodoFilter.Important))
            assertEquals(listOf("a"), expectMostRecentItem().visibleItems.map { it.title })
        }
    }

    @Test
    fun `remove shows an undo toast and undo restores the item`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        repo.add("b")
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.Remove(a.id))
            val removed = expectMostRecentItem()
            assertEquals(listOf("b"), removed.items.map { it.title })
            assertEquals(true, removed.toast?.canUndo)
            removed.eventSink(TodoListEvent.Undo)
            val restored = expectMostRecentItem()
            assertEquals(listOf("a", "b"), restored.items.map { it.title })
            assertNull(restored.toast)
        }
    }

    @Test
    fun `typing clears the error`() = runTest {
        val presenter = TodoListPresenter(FakeTodoRepository())
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.Add)
            awaitItem().eventSink(TodoListEvent.UpdateTitle("x"))
            assertNull(expectMostRecentItem().errorMessage)
        }
    }

    @Test
    fun `empty title shows an error`() = runTest {
        val presenter = TodoListPresenter(FakeTodoRepository())
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.Add)
            assertNotNull(awaitItem().errorMessage)
        }
    }
}
