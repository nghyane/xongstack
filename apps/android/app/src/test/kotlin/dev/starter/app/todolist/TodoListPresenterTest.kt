package dev.starter.app.todolist

import app.cash.molecule.RecompositionMode
import app.cash.molecule.moleculeFlow
import app.cash.turbine.test
import dev.starter.core.todo.Todo
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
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

    @Test
    fun `rename edits in place and saves on commit`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.BeginRename(a.id))
            val editing = expectMostRecentItem()
            assertEquals(a.id, editing.editingId)
            assertEquals("a", editing.editTitle)
            editing.eventSink(TodoListEvent.UpdateRename("  b  "))
            expectMostRecentItem().eventSink(TodoListEvent.CommitRename)
            val saved = expectMostRecentItem()
            assertEquals(listOf("b"), saved.items.map { it.title })
            assertNull(saved.editingId)
            assertNull(saved.editError)
        }
    }

    @Test
    fun `blank rename shows an error, keeps editing, and typing clears it`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.BeginRename(a.id))
            expectMostRecentItem().eventSink(TodoListEvent.UpdateRename(" "))
            expectMostRecentItem().eventSink(TodoListEvent.CommitRename)
            val failed = expectMostRecentItem()
            assertEquals("Hãy nhập nội dung công việc.", failed.editError)
            assertEquals(a.id, failed.editingId)
            assertEquals(listOf("a"), failed.items.map { it.title })
            failed.eventSink(TodoListEvent.UpdateRename("x"))
            assertNull(expectMostRecentItem().editError)
        }
    }

    @Test
    fun `cancel rename keeps the old title`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.BeginRename(a.id))
            expectMostRecentItem().eventSink(TodoListEvent.UpdateRename("b"))
            expectMostRecentItem().eventSink(TodoListEvent.CancelRename)
            val state = expectMostRecentItem()
            assertNull(state.editingId)
            assertEquals(listOf("a"), state.items.map { it.title })
        }
    }

    @Test
    fun `leaving the editor keeps a valid edit and drops an invalid one`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        val b = repo.add("b").getOrThrow()
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.BeginRename(a.id))
            expectMostRecentItem().eventSink(TodoListEvent.UpdateRename("a2"))
            val typing = expectMostRecentItem()
            // Blur of another row's editor (e.g. one that just closed) is ignored.
            typing.eventSink(TodoListEvent.EndRename(b.id))
            expectNoEvents()
            typing.eventSink(TodoListEvent.EndRename(a.id))
            val kept = expectMostRecentItem()
            assertNull(kept.editingId)
            assertEquals(listOf("a2", "b"), kept.items.map { it.title })

            kept.eventSink(TodoListEvent.BeginRename(b.id))
            expectMostRecentItem().eventSink(TodoListEvent.UpdateRename(""))
            expectMostRecentItem().eventSink(TodoListEvent.EndRename(b.id))
            val dropped = expectMostRecentItem()
            assertNull(dropped.editingId)
            assertNull(dropped.editError)
            assertEquals(listOf("a2", "b"), dropped.items.map { it.title })
        }
    }

    @Test
    fun `starting another rename saves the previous one, switching lists ends editing`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        val b = repo.add("b").getOrThrow()
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.BeginRename(a.id))
            expectMostRecentItem().eventSink(TodoListEvent.UpdateRename("a2"))
            expectMostRecentItem().eventSink(TodoListEvent.BeginRename(b.id))
            val second = expectMostRecentItem()
            assertEquals(b.id, second.editingId)
            assertEquals("b", second.editTitle)
            assertEquals(listOf("a2", "b"), second.items.map { it.title })
            second.eventSink(TodoListEvent.SelectFilter(TodoFilter.Important))
            assertNull(expectMostRecentItem().editingId)
        }
    }

    @Test
    fun `deleting the row being renamed ends editing`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.BeginRename(a.id))
            expectMostRecentItem().eventSink(TodoListEvent.Remove(a.id))
            val state = expectMostRecentItem()
            assertNull(state.editingId)
            state.eventSink(TodoListEvent.Undo)
            assertNull(expectMostRecentItem().editingId)
        }
    }

    @Test
    fun `subtitle and progress follow the counts`() = runTest {
        val empty = TodoListPresenter(FakeTodoRepository())
        moleculeFlow(RecompositionMode.Immediate) { empty.present() }.test {
            val state = awaitItem()
            assertEquals("Chưa có việc nào", state.subtitle)
            assertFalse(state.showsProgress)
        }
        val presenter = TodoListPresenter(FakeTodoRepository(listOf(Todo(1, "a", done = false), Todo(2, "b", done = false))))
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            val two = awaitItem()
            assertEquals("Còn 2 việc", two.subtitle)
            assertTrue(two.showsProgress)
            two.eventSink(TodoListEvent.Toggle(1))
            var half = awaitItem()
            while (half.doneCount == 0) half = awaitItem()
            assertEquals("Còn 1 việc · xong 1", half.subtitle)
            assertEquals(0.5f, half.progress)
            cancelAndIgnoreRemainingEvents() // the settle timer emits again
        }
    }

    @Test
    fun `empty Dang lam celebrates only when everything is done`() = runTest {
        val presenter = TodoListPresenter(FakeTodoRepository(listOf(Todo(1, "a", done = false))))
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.SelectFilter(TodoFilter.Active))
            val open = expectMostRecentItem()
            assertFalse("open work left", open.celebrates)
            open.eventSink(TodoListEvent.Toggle(1))
            var done = awaitItem()
            while (done.doneCount == 0) done = awaitItem()
            assertTrue(done.visibleItems.isEmpty())
            assertTrue(done.celebrates)
            assertEquals("Xong cả 1 việc", done.subtitle)
            done.eventSink(TodoListEvent.SelectFilter(TodoFilter.All))
            assertFalse("only the Đang làm list celebrates", expectMostRecentItem().celebrates)
            cancelAndIgnoreRemainingEvents()
        }
        val empty = TodoListPresenter(FakeTodoRepository())
        moleculeFlow(RecompositionMode.Immediate) { empty.present() }.test {
            awaitItem().eventSink(TodoListEvent.SelectFilter(TodoFilter.Active))
            assertFalse("nothing was ever done", expectMostRecentItem().celebrates)
        }
    }

    @Test
    fun `a change that was not saved says so, in words a person reads`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        repo.failSaves = true
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.Toggle(a.id))
            val state = expectMostRecentItem()
            assertEquals(TodoListPresenter.STORAGE_ERROR, state.toast?.message)
            assertFalse(state.toast!!.canUndo)
            assertFalse(state.items.single().done)
        }
    }

    @Test
    fun `a failed undo keeps Undo on screen`() = runTest {
        val repo = FakeTodoRepository()
        val a = repo.add("a").getOrThrow()
        val presenter = TodoListPresenter(repo)
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            awaitItem().eventSink(TodoListEvent.Remove(a.id))
            repo.failSaves = true
            expectMostRecentItem().eventSink(TodoListEvent.Undo)
            val state = expectMostRecentItem()
            assertEquals(true, state.toast?.canUndo)
            assertEquals(TodoListPresenter.STORAGE_ERROR, state.toast?.message)
            repo.failSaves = false
            state.eventSink(TodoListEvent.Undo)
            assertEquals(listOf("a"), expectMostRecentItem().items.map { it.title })
        }
    }

    @Test
    fun `an unreadable saved list is announced and the notice stays`() = runTest {
        val presenter = TodoListPresenter(FakeTodoRepository(openFailed = true))
        moleculeFlow(RecompositionMode.Immediate) { presenter.present() }.test {
            val toast = expectMostRecentItem().toast
            assertEquals(TodoListPresenter.OPEN_ERROR, toast?.message)
            assertEquals(true, toast?.sticky)
        }
    }
}
