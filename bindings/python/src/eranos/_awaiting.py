"""Await the generated module's calls, and turn the cancellation of their task into the library's."""

import asyncio
import contextlib
import dataclasses
from collections.abc import Callable, Coroutine
from typing import Any, Final, Protocol, final

from eranos._internal import eranos as generated

__all__: Final[tuple[str, ...]] = ('answered', 'granted')


class _Handle(Protocol):
    """A generated read or write handle, which holds the group's lock until it is released."""

    def release(self) -> None:
        """Release the lock."""


@final
@dataclasses.dataclass(frozen=True, slots=True, kw_only=True)
class _Settled[Answer]:
    """A call the library settled: answered, refused, or cancelled."""

    call: Final[asyncio.Task[Answer]]
    """The call's task, done."""

    cancellation: Final[asyncio.CancelledError | None]
    """The cancellation of the awaiting task, if one came before the call was done."""


async def _settled[*Arguments, Answer](
    call: Callable[[*Arguments, generated.Cancellation], Coroutine[Any, Any, Answer]], *arguments: *Arguments
) -> _Settled[Answer]:
    """
    Run call to its end, and ask the library to cancel it when the awaiting task is cancelled.

    The call runs in a task of its own, which no cancellation reaches: the generated code frees a call it stops awaiting, and
    drops the answer the library already gave, with the lock a granted handle holds.

    Args:
        call: The generated call, which takes a cancellation last.
        arguments: What the call takes before it, by position, since each generated call names its own.

    Returns:
        The settled call.

    """
    cancellation: Final[generated.Cancellation] = generated.Cancellation()
    running: Final[asyncio.Task[Answer]] = asyncio.ensure_future(call(*arguments, cancellation))
    cancelled: asyncio.CancelledError | None = None

    try:
        await asyncio.wait([running])
    except asyncio.CancelledError as error:
        cancelled = error
        cancellation.cancel()

    while not running.done():
        # The library answers a cancelled call at its next yield, so a further cancellation changes nothing.
        with contextlib.suppress(asyncio.CancelledError):
            await asyncio.wait([running])

    return _Settled(call=running, cancellation=cancelled)


async def answered[*Arguments, Answer](
    call: Callable[[*Arguments, generated.Cancellation], Coroutine[Any, Any, Answer]], *arguments: *Arguments
) -> Answer:
    """
    Await call, and return its answer even when the awaiting task was cancelled once the library had completed it.

    So a cancelled call always leaves the group as it was.

    Args:
        call: The generated call, which takes a cancellation last.
        arguments: What the call takes before it, by position, since each generated call names its own.

    Returns:
        The library's answer.

    """
    settled: Final[_Settled[Answer]] = await _settled(call, *arguments)

    return settled.call.result()


async def granted[Handle: _Handle](call: Callable[[generated.Cancellation], Coroutine[Any, Any, Handle]]) -> Handle:
    """
    Await call, which takes the group's lock, and release the lock when it was granted to a task cancelled meanwhile.

    Args:
        call: The generated call.

    Returns:
        The handle, which holds the lock.

    """
    settled: Final[_Settled[Handle]] = await _settled(call)
    handle: Final[Handle] = settled.call.result()

    if settled.cancellation is not None:
        # The awaiting task may drop what a cancelled call returns, and the lock would stay held until it is collected.
        handle.release()

        raise settled.cancellation

    return handle
