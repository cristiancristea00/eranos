internal import EranosGenerated

/// Runs `body`, which calls the generated code, and reports what it throws as an ``EranosError``.
///
/// The generated code throws untyped errors: the library's error, or one of UniFFI's own, which
/// the library's calls never cause. Every call of the package goes through this function or its
/// asynchronous twin, so the one conversion lives here.
internal func converting<Value>(_ body: () throws -> Value) throws(EranosError) -> Value {
    do {
        return try body()
    } catch let error as EranosGenerated.EranosError {
        throw .init(error)
    } catch {
        throw .unexpected(detail: .init(describing: error))
    }
}

/// `value` as the 32-bit integer the library takes, or the error `refusal` makes, which is the
/// library's own for the value, for an integer outside that range.
///
/// Without this check, `Int32(_:)` would stop the app on such an integer before the library saw
/// it.
internal func checked32Bits(_ value: Int, _ refusal: () -> EranosError) throws(EranosError) -> Int32 {
    guard let narrow: Int32 = .init(exactly: value) else {
        throw refusal()
    }

    return narrow
}

/// What `make` returns, or a `DecodingError` that carries the library's refusal of the data
/// `decoder` holds, so that a decoded value is one the library accepts.
internal func decoded<Value>(_ decoder: any Decoder, _ make: () throws(EranosError) -> Value) throws(DecodingError) -> Value {
    do {
        return try make()
    } catch {
        throw .dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: error.detail, underlyingError: error))
    }
}

/// Runs `body`, which calls the generated code with a cancellation, and reports what it throws
/// as an ``EranosError``.
///
/// Cancelling the task cancels the cancellation, so the library's call stops at its next yield,
/// or at once while it waits for the group's lock, and throws ``EranosError/cancelled(detail:)``,
/// leaving the group as it was.
internal func converting<Value: Sendable>(
    _ body: @Sendable (EranosGenerated.Cancellation) async throws -> Value
) async throws(EranosError) -> Value {
    let cancellation: EranosGenerated.Cancellation = .init()

    do {
        return try await withTaskCancellationHandler {
            // The library wakes a waiting call while it holds the lock of the group's queue. An
            // executor that runs a task at once, on the thread that resumes it, would poll the call
            // again there and wait for that lock for good, so a task with an executor of its own
            // runs the call on the pool. A task without one is there already, as is every task of
            // the older systems, which have no executors for tasks.
            if #available(iOS 18, macCatalyst 18, macOS 15, tvOS 18, visionOS 2, watchOS 11, *),
               unsafe withUnsafeCurrentTask(body: { task in unsafe nil != task?.unownedTaskExecutor }) {
                return try await withTaskExecutorPreference(globalConcurrentExecutor) {
                    try await body(cancellation)
                }
            }

            return try await body(cancellation)
        } onCancel: {
            cancellation.cancel()
        }
    } catch let error as EranosGenerated.EranosError {
        throw .init(error)
    } catch {
        throw .unexpected(detail: .init(describing: error))
    }
}
