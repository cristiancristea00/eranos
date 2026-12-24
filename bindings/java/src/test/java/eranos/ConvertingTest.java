// The conversion of the generated code's calls and futures. A future whose cancellation did not
// reach the library's call would let a change land after the app gave it up; one that stayed
// pending on a failed conversion would hang the caller; and a failure other than the library's,
// dressed as one, would hide a defect in the bindings.

package eranos;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;

import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CompletionException;
import java.util.concurrent.ExecutionException;

/** The calls, the futures, and the failures that are not the library's. */
final class ConvertingTest {
    /**
     * A cancellation that completed the future itself would hide the answer of a call the library
     * had already completed, and one that reached the generated future would drop that answer.
     */
    @Test
    void aCancelledFutureReportsTheLibrarysAnswer() {
        final CompletableFuture<String> generated = new CompletableFuture<>();
        final CompletableFuture<Integer> future =
                Converting.answered(_ -> generated, String::length);

        assertFalse(future.cancel(true));
        assertFalse(generated.isDone());

        generated.complete("done");
        assertEquals(4, future.join());
        assertFalse(future.cancel(true));
    }

    /**
     * An answer that replaced what a timeout completed the future with, or that failed the
     * callback, would change what the caller already saw.
     */
    @Test
    void anAnswerToAFinishedFutureIsDropped() {
        final CompletableFuture<String> generated = new CompletableFuture<>();
        final CompletableFuture<Integer> future =
                Converting.answered(_ -> generated, String::length);

        assertTrue(future.complete(0));

        generated.complete("done");
        assertEquals(0, future.join());
    }

    /**
     * A conversion that threw inside the future's callback would leave the future pending forever,
     * and the caller waiting on it.
     */
    @Test
    void aConversionThatFailsFailsTheFuture() {
        final IllegalStateException failure = new IllegalStateException("conversion");
        final CompletableFuture<Integer> future =
                Converting.answered(
                        _ -> CompletableFuture.completedFuture("done"),
                        value -> {
                            throw failure;
                        });
        final ExecutionException execution = assertThrows(ExecutionException.class, future::get);

        assertSame(failure, execution.getCause());
    }

    /**
     * The library's failure delivered through a dependent stage would reach the caller wrapped
     * twice, and anything that is not the library's failure would be taken for one.
     */
    @Test
    void aFailureIsUnwrappedAndConvertedOnlyWhenItIsTheLibrarys() {
        final eranos.internal.EranosException released =
                new eranos.internal.EranosException.Released("gone");
        final Throwable unwrapped = Converting.convertedCause(new CompletionException(released));

        assertEquals(IllegalStateException.class, unwrapped.getClass());
        assertEquals("gone", unwrapped.getMessage());

        final RuntimeException defect = new RuntimeException("defect");
        assertSame(defect, Converting.convertedCause(defect));
        assertSame(defect, Converting.convertedCause(new CompletionException(defect)));

        final CompletionException empty = new CompletionException(null);
        assertSame(empty, Converting.convertedCause(empty));
    }

    /**
     * A call the library refuses only on a platform without threads that still reported a refusal
     * would otherwise force every caller to catch a checked exception that never comes.
     */
    @Test
    void aRefusalOfAnUnfailingCallIsUnchecked() {
        final IllegalStateException call =
                assertThrows(
                        IllegalStateException.class,
                        () ->
                                Converting.callUnfailing(
                                        () -> {
                                            throw new eranos.internal.EranosException.ExpenseGroup(
                                                    new eranos.internal.ExpenseGroupFailure.Busy(),
                                                    "busy");
                                        }));
        assertEquals("busy", call.getMessage());
        assertEquals(EranosException.ExpenseGroup.class, call.getCause().getClass());

        final IllegalStateException run =
                assertThrows(
                        IllegalStateException.class,
                        () ->
                                Converting.runUnfailing(
                                        () -> {
                                            throw new eranos.internal.EranosException.ExpenseGroup(
                                                    new eranos.internal.ExpenseGroupFailure.Busy(),
                                                    "busy");
                                        }));
        assertEquals("busy", run.getMessage());

        final EranosException.ExpenseGroup refused =
                assertThrows(
                        EranosException.ExpenseGroup.class,
                        () ->
                                Converting.run(
                                        () -> {
                                            throw new eranos.internal.EranosException.ExpenseGroup(
                                                    new eranos.internal.ExpenseGroupFailure.Busy(),
                                                    "busy");
                                        }));
        assertEquals(new ExpenseGroupFailure.Busy(), refused.failure());
    }
}
