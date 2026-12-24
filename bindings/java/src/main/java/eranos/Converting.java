package eranos;

import eranos.internal.Cancellation;

import java.util.concurrent.CancellationException;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CompletionException;
import java.util.function.Consumer;
import java.util.function.Function;

/**
 * The calls into the generated code, and the conversion of what it reports into this package's
 * exceptions.
 */
final class Converting {
    private Converting() {}

    /**
     * A call of the generated code that returns a value, and reports the library's failure as the
     * generated exception.
     *
     * @param <Answer> what the call returns
     */
    @FunctionalInterface
    interface Call<Answer> {
        /**
         * Makes the call.
         *
         * @return what the call returns
         * @throws eranos.internal.EranosException the library's failure
         */
        Answer call() throws eranos.internal.EranosException;
    }

    /**
     * A call of the generated code that returns nothing, and reports the library's failure as the
     * generated exception.
     */
    @FunctionalInterface
    interface Action {
        /**
         * Makes the call.
         *
         * @throws eranos.internal.EranosException the library's failure
         */
        void run() throws eranos.internal.EranosException;
    }

    /**
     * Makes {@code call} and throws what it reports as this package's exception.
     *
     * @param <Answer> what the call returns
     * @param call the call
     * @return what the call returns
     * @throws EranosException the library's failure
     */
    static <Answer> Answer call(final Call<Answer> call) throws EranosException {
        try {
            return call.call();
        } catch (final eranos.internal.EranosException exception) {
            throw thrown(exception);
        }
    }

    /**
     * Makes {@code action} and throws what it reports as this package's exception.
     *
     * @param action the call
     * @throws EranosException the library's failure
     */
    static void run(final Action action) throws EranosException {
        try {
            action.run();
        } catch (final eranos.internal.EranosException exception) {
            throw thrown(exception);
        }
    }

    /**
     * Makes {@code call}, which the library refuses only on a platform without threads, and throws
     * what it reports as an unchecked exception.
     *
     * @param <Answer> what the call returns
     * @param call the call
     * @return what the call returns
     */
    static <Answer> Answer callUnfailing(final Call<Answer> call) {
        try {
            return call(call);
        } catch (final EranosException exception) {
            throw new IllegalStateException(exception.getMessage(), exception);
        }
    }

    /**
     * Makes {@code action}, which the library refuses only on a platform without threads, and
     * throws what it reports as an unchecked exception.
     *
     * @param action the call
     */
    static void runUnfailing(final Action action) {
        callUnfailing(
                () -> {
                    action.run();

                    return null;
                });
    }

    /**
     * The future of {@code call}, converted by {@code conversion}, whose cancellation asks the
     * library to cancel the call and then reports the library's answer.
     *
     * <p>So the future is cancelled only when the call left the group as it was: cancelling it
     * returns false, and it stays pending, until the library answers.
     *
     * @param <Generated> what the generated call returns
     * @param <Answer> what the future returns
     * @param call the generated call, which takes a cancellation
     * @param conversion the conversion of its result
     * @return the future
     */
    static <Generated, Answer> CompletableFuture<Answer> answered(
            final Function<Cancellation, CompletableFuture<Generated>> call,
            final Function<Generated, Answer> conversion) {
        final Cancellation cancellation = new Cancellation();
        final CompletableFuture<Answer> future =
                new CompletableFuture<>() {
                    @Override
                    public boolean cancel(final boolean mayInterruptIfRunning) {
                        if (!isDone()) {
                            cancellation.cancel();
                        }

                        return isCancelled();
                    }
                };

        settle(future, cancellation, call, conversion, _ -> {});

        return future;
    }

    /**
     * The future of {@code call}, which takes the group's lock, converted by {@code conversion}.
     *
     * <p>A handle granted once the future is done, because it was cancelled or timed out, reaches
     * no caller, and its lock would stay held until it is collected, so {@code release} takes it.
     *
     * @param <Generated> what the generated call returns
     * @param <Handle> what the future returns
     * @param call the generated call, which takes a cancellation
     * @param conversion the conversion of its result
     * @param release what releases the handle's lock
     * @return the future
     */
    static <Generated, Handle> CompletableFuture<Handle> granted(
            final Function<Cancellation, CompletableFuture<Generated>> call,
            final Function<Generated, Handle> conversion,
            final Consumer<Handle> release) {
        final CompletableFuture<Handle> future = new CompletableFuture<>();
        settle(future, new Cancellation(), call, conversion, release);

        return future;
    }

    /**
     * Makes {@code call} and completes {@code future} with its converted answer, or gives the
     * answer to {@code late} when the future was done before; a future that is done first, by a
     * timeout for one, cancels the call.
     *
     * <p>The generated future is never cancelled: the generated code frees a call it stops
     * awaiting, and drops the answer the library already gave.
     *
     * @param <Generated> what the generated call returns
     * @param <Answer> what the future returns
     * @param future the future to complete
     * @param cancellation the call's cancellation
     * @param call the generated call
     * @param conversion the conversion of its result
     * @param late what takes an answer the future could not
     */
    private static <Generated, Answer> void settle(
            final CompletableFuture<Answer> future,
            final Cancellation cancellation,
            final Function<Cancellation, CompletableFuture<Generated>> call,
            final Function<Generated, Answer> conversion,
            final Consumer<Answer> late) {
        final CompletableFuture<Generated> generated = call.apply(cancellation);
        // The stages whenComplete returns carry only what their actions throw, and the actions
        // throw nothing: every outcome, a failed conversion included, completes the future.
        final var _ =
                future.whenComplete(
                        (_, _) -> {
                            if (!generated.isDone()) {
                                cancellation.cancel();
                            }
                        });
        final var _ =
                generated.whenComplete(
                        (value, failure) -> {
                            if (null != failure) {
                                future.completeExceptionally(convertedCause(failure));

                                return;
                            }

                            try {
                                final Answer answer = conversion.apply(value);

                                if (!future.complete(answer)) {
                                    late.accept(answer);
                                }
                            } catch (final RuntimeException exception) {
                                future.completeExceptionally(exception);
                            }
                        });
    }

    /**
     * The exception a failed future reports for {@code failure}: the library's failure as this
     * package's exception, and anything else as it is.
     *
     * @param failure what the generated future failed with, perhaps wrapped by a dependent stage
     * @return the exception
     */
    static Throwable convertedCause(final Throwable failure) {
        final Throwable cause =
                failure instanceof CompletionException && null != failure.getCause()
                        ? failure.getCause()
                        : failure;

        return cause instanceof final eranos.internal.EranosException exception
                ? converted(exception)
                : cause;
    }

    /**
     * The exception this package throws for {@code exception}: the library's failure as an {@link
     * EranosException}, a call the program should not make as the standard exception for it, and a
     * cancelled call as a {@link CancellationException}.
     *
     * @param exception the generated code's exception
     * @return the exception to throw
     */
    static Exception converted(final eranos.internal.EranosException exception) {
        return EranosException.converted(exception);
    }

    /**
     * The exception to throw for {@code exception}: the unchecked ones thrown here, and the
     * library's failure returned for the caller to throw, so that the compiler sees it thrown.
     *
     * @param exception the generated code's exception
     * @return the library's failure
     */
    private static EranosException thrown(final eranos.internal.EranosException exception) {
        final Exception converted = converted(exception);

        if (converted instanceof final RuntimeException unchecked) {
            throw unchecked;
        }

        return (EranosException) converted;
    }
}
