package eranos

import eranos.internal.Cancellation
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.async
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import kotlin.coroutines.cancellation.CancellationException

/**
 * Awaits [call], and returns the library's answer even when the coroutine was cancelled once the library had completed the
 * call, so a call that ends in a cancellation always leaves the group as it was.
 */
internal suspend fun <Answer> answered(call: suspend (Cancellation) -> Answer): Answer = settled(call) { answer, _ -> answer }

/**
 * Awaits [call], which takes the group's lock, and gives the handle to [release] when the lock was granted to a coroutine
 * cancelled meanwhile: a caller such as `withTimeout` drops what a cancelled call returns, and the lock would stay held until
 * the handle is collected.
 */
internal suspend fun <Handle> granted(
    release: (Handle) -> Unit,
    call: suspend (Cancellation) -> Handle,
): Handle =
    settled(call) { handle, cancelled ->
        release(handle)
        throw cancelled
    }

/**
 * Runs [call] to its end, asks the library to cancel it when the coroutine is cancelled, and returns its answer, or what
 * [late] makes of an answer that came after the cancellation.
 *
 * The call runs in a coroutine of its own, which no cancellation reaches: the generated code frees a call it stops awaiting,
 * and drops the answer the library already gave, with the lock a granted handle holds. It starts on the caller's thread, so a
 * call that need not wait changes no thread, and resumes on [Dispatchers.Default]: the library wakes a waiting call while it
 * holds the lock of its queue, so a call that resumed on that thread at once, as one on Android's `Main.immediate` would,
 * would wait for that lock for good.
 */
@Suppress("InjectDispatcher") // The dispatcher keeps the library's locks apart from the caller's thread, so none is a choice.
private suspend inline fun <Answer> settled(
    noinline call: suspend (Cancellation) -> Answer,
    late: (Answer, CancellationException) -> Answer,
): Answer {
    currentCoroutineContext().ensureActive()

    return Cancellation().use { cancellation ->
        val running = CoroutineScope(Dispatchers.Default).async(start = CoroutineStart.UNDISPATCHED) { call(cancellation) }

        try {
            running.await()
        } catch (cancelled: CancellationException) {
            cancellation.cancel()
            late(withContext(NonCancellable) { running.await() }, cancelled)
        }
    }
}
