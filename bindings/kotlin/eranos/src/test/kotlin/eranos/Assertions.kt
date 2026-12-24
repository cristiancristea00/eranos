package eranos

import org.junit.jupiter.api.assertThrows as assertThrowsUnit

/**
 * Checks that [call] throws a [Refused], and returns it. JUnit's own takes a block without a result, in which the compiler
 * reports the answer that a call would have given as unused.
 */
@IgnorableReturnValue
internal inline fun <reified Refused : Throwable> assertThrows(call: () -> Any?): Refused = assertThrowsUnit<Refused> { val _ = call() }
