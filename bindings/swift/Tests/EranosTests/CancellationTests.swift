// Cancelling the task of an asynchronous call, and resuming one, while the group's lock changes hands. The library's
// answer and the cancellation race: a layer that dropped the answer, or the handle it holds, would lose a change the
// group made or keep its lock for good, and one that resumed a call under the library's own lock would hang the app.

private import Dispatch
@testable private import Eranos
private import Testing

/// How often a cancellation races with the library's answer, so that each of the two comes first in some round.
private let rounds = 200

/// What ends a task group while one of its calls waits for the group's lock.
private struct Interrupted: Error {}

/// What cancels a call's task.
private enum Interruption: CaseIterable {
    /// Another task of its task group throws.
    case siblingThrows

    /// The deadline that a task of its task group keeps passes.
    case deadlinePasses

    /// Runs `call`, which waits for the group's lock, in a task group that this interruption ends while `release` frees
    /// the lock, `round` moving the release from before the cancellation to after it.
    fileprivate func interrupt(
        inRound round: Int,
        _ call: @escaping @Sendable () async throws -> Void,
        whileReleasing release: @escaping @Sendable () -> Void
    ) async {
        await #expect(throws: Interrupted.self) {
            try await withThrowingTaskGroup(of: Void.self) { tasks in
                tasks.addTask(operation: call)

                tasks.addTask {
                    for _ in 0..<(round % 16) {
                        await Task.yield()
                    }

                    release()
                }

                tasks.addTask {
                    if .deadlinePasses == self {
                        try await Task.sleep(for: .microseconds(10))
                    }

                    throw Interrupted()
                }

                // Throws the first error, and the task group then cancels the tasks left and waits for them.
                for try await _ in tasks {}
            }
        }
    }
}

/// The identifier of the member a call reported as added, or nil for a call that reported none.
private actor Report {
    fileprivate private(set) var added: Member.ID?

    fileprivate func add(_ member: Member.ID) {
        self.added = member
    }
}

/// A change reported as cancelled although the group holds it would be made twice by an app that tries again, and one
/// reported as made although the group lacks it would be lost.
@Test(.timeLimit(.minutes(1)), arguments: Interruption.allCases)
private func aCancelledCallReportsWhatItChanged(interruption: Interruption) async throws {
    let group = try Flat().group

    for round in 0..<rounds {
        let carol: Member = .init(firstName: "Carol")
        let report: Report = .init()
        let reader = try await group.read()

        await interruption.interrupt(inRound: round) {
            await report.add(try await group.add(carol))
        } whileReleasing: {
            reader.release()
        }

        #expect(try await report.added == group.member(withID: carol.id)?.id)
    }

    try await group.rename(to: "Home")
    #expect(try await "Home" == group.name())
}

/// A lock granted to a call whose task was cancelled meanwhile, and never released, would keep every later call of the
/// group waiting for good.
@Test(.timeLimit(.minutes(1)), arguments: Interruption.allCases)
private func aHandleGrantedToACancelledTaskIsReleased(interruption: Interruption) async throws {
    let group = try Flat().group

    for round in 0..<rounds {
        let writer = try await group.write()

        await interruption.interrupt(inRound: round) {
            _ = try await group.write()
        } whileReleasing: {
            writer.release()
        }

        let holder = try await group.write()

        await interruption.interrupt(inRound: round) {
            _ = try await group.read()
        } whileReleasing: {
            holder.release()
        }

        try await group.rename(to: "Home \(round)")
        #expect(try await "Home \(round)" == group.name())
    }
}

/// A call that kept waiting for the lock once its task was cancelled would hold the app's task group until another task
/// released the lock.
@Test(.timeLimit(.minutes(1)), arguments: Interruption.allCases)
private func aWaitingCallStopsWhenItsTaskIsCancelled(interruption: Interruption) async throws {
    let group = try Flat().group
    let reader = try await group.read()

    await interruption.interrupt(inRound: 0) {
        await #expect(throws: EranosError.cancelled(detail: "the call was cancelled")) {
            try await group.rename(to: "Home")
        }
    } whileReleasing: {
        // The reader keeps the lock, so only the cancellation ends the call.
    }

    #expect(try "Flat" == reader.name())
    reader.release()

    try await group.rename(to: "Home")
    #expect(try await "Home" == group.name())
}

/// An answer the library gave before the cancellation, reported as cancelled, would hide what the call did.
@Test
private func anAnswerGivenBeforeTheCancellationIsReported() async throws {
    let group = try Flat().group
    let carol: Member = .init(firstName: "Carol")

    let adding: Task<Member.ID, any Error> = .init {
        try await converting { _ in
            let added = try await group.add(carol)
            withUnsafeCurrentTask { task in task?.cancel() }

            return added
        }
    }

    #expect(try await carol.id == adding.value)
    #expect(try await carol == group.member(withID: carol.id))
}

/// An executor that runs a task on the thread that resumes it, at once, as an app's own executor may.
@available(iOS 18, macCatalyst 18, macOS 15, tvOS 18, visionOS 2, watchOS 11, *)
private final class ResumingExecutor: TaskExecutor {
    fileprivate func enqueue(_ job: consuming ExecutorJob) {
        job.runSynchronously(on: self.asUnownedTaskExecutor())
    }
}

/// A call that resumed on the thread that releases the lock would wait there for the lock of the library's queue, which
/// that thread holds while it wakes the call, and hang the app.
@available(iOS 18, macCatalyst 18, macOS 15, tvOS 18, visionOS 2, watchOS 11, *)
@Test
private func aCallThatResumesOnTheReleasingThreadDoesNotHangIt() async throws {
    let group = try Flat().group
    let writer = try await group.write()
    let renaming: Task<Void, any Error> = .init(executorPreference: ResumingExecutor()) { try await group.rename(to: "Home") }
    let (ends, end) = AsyncStream<Bool>.makeStream()

    // Off the pool, whose threads the rest of the test needs, and against a clock, so that a release that hangs fails the
    // test instead of hanging it.
    DispatchQueue.global().async {
        writer.release()
        end.yield(true)
    }

    DispatchQueue.global().asyncAfter(deadline: .now() + .seconds(10)) { end.yield(false) }

    let released = await ends.first { _ in true }
    try #require(true == released)

    try await renaming.value
    #expect(try await "Home" == group.name())
}
