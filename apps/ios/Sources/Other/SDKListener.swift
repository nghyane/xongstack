import Foundation
import AppCoreFFI

/// Generic bridge from uniffi callback interfaces to Swift concurrency
/// (pattern from Element X `SDKListener.swift`).
///
/// Rust calls `onUpdate` on a background thread. `onMainActor` funnels values through
/// an `AsyncStream`, so they are delivered in order, one at a time, on the main actor.
final nonisolated class SDKListener<T: Sendable>: Sendable {
    private let onUpdateClosure: @Sendable (T) -> Void

    init(_ onUpdate: @escaping @Sendable (T) -> Void) {
        onUpdateClosure = onUpdate
    }

    static func onMainActor(_ onUpdate: @escaping @MainActor (T) -> Void) -> SDKListener<T> {
        let (stream, continuation) = AsyncStream<T>.makeStream()
        Task { @MainActor in
            for await value in stream { onUpdate(value) }
        }
        let wrapper = ContinuationWrapper(continuation)
        return SDKListener { value in wrapper.continuation.yield(value) }
    }

    fileprivate func emit(_ value: T) { onUpdateClosure(value) }
}

/// Finishes the stream when the listener (and thus the Rust side) lets go of it.
private final nonisolated class ContinuationWrapper<T: Sendable>: Sendable {
    let continuation: AsyncStream<T>.Continuation
    init(_ continuation: AsyncStream<T>.Continuation) { self.continuation = continuation }
    deinit { continuation.finish() }
}

// One constrained extension per uniffi callback interface.
nonisolated extension SDKListener: TodoListListener where T == [TodoListUpdate] {
    func onUpdate(updates: [TodoListUpdate]) { emit(updates) }
}
