"""End-to-end smoke test of the real FFI surface (same C ABI Swift/Kotlin use).

Runs on Linux CI without Xcode or Android: exercises objects, errors, callback
listeners, TaskHandle and async methods through uniffi's Python bindings.

    scripts/gen-bindings.sh --languages python
    python3 -I tests/ffi_smoke.py
"""
import asyncio
import os
import sys
import threading

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "target", "bindings", "python"))
import app_ffi as ffi  # noqa: E402


class Recorder(ffi.TodoListListener):
    def __init__(self):
        self.updates = []
        self.event = threading.Event()

    def on_update(self, updates):
        self.updates.extend(updates)
        self.event.set()


def wait_for(rec, n):
    for _ in range(50):
        if len(rec.updates) >= n:
            return
        rec.event.wait(0.05)
        rec.event.clear()
    raise AssertionError(f"expected {n} updates, got {rec.updates}")


def main():
    svc = ffi.TodoService()
    svc.add("existing")

    rec = Recorder()
    handle = svc.subscribe(rec)
    assert isinstance(rec.updates[0], ffi.TodoListUpdate.RESET), rec.updates
    assert len(rec.updates[0].values) == 1

    added = svc.add("from python")
    wait_for(rec, 2)
    assert rec.updates[1] == ffi.TodoListUpdate.PUSH_BACK(value=added), rec.updates[1]

    try:
        svc.add("   ")
        raise AssertionError("expected EmptyTitle")
    except ffi.TodoServiceError.EmptyTitle:
        pass

    starred = svc.toggle_important(added.id)
    assert starred.important
    wait_for(rec, 3)

    n = asyncio.run(svc.import_samples(2))
    assert n == 2 and len(svc.items()) == 4
    wait_for(rec, 5)

    removal = svc.remove(added.id)
    assert removal.count() == 1 and len(svc.items()) == 3
    svc.restore(removal)
    svc.restore(removal)  # idempotent
    assert len(svc.items()) == 4
    cleared = svc.clear_completed()
    assert cleared.count() == 0

    handle.cancel()
    assert svc.remaining_count() == 4

    # Persistence: a reopened service sees what was saved; a broken file is an error.
    import tempfile, os
    with tempfile.TemporaryDirectory() as d:
        path = os.path.join(d, "todos.json")
        saved = ffi.TodoService.open(path)
        saved.add("Mua sữa")
        del saved
        assert [t.title for t in ffi.TodoService.open(path).items()] == ["Mua sữa"]
        with open(path, "w") as f:
            f.write("garbage")
        try:
            ffi.TodoService.open(path)
            raise AssertionError("expected Storage error")
        except ffi.TodoServiceError.Storage:
            pass

    print("ffi smoke test OK, core", ffi.core_version())


if __name__ == "__main__":
    main()
