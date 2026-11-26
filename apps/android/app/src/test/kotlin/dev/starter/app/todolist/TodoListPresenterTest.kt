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
    fun `empty title shows an error`() = runTest {
        val presenter = TodoListPresenter(FakeTodoRepository())
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.Add)
            assertNotNull(awaitItem().errorMessage)
        }
    }
}
