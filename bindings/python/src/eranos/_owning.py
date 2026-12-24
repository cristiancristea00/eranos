"""Keep an object that frees memory of the library the only owner of it."""

from typing import ClassVar, Final, NoReturn, override

__all__: Final[tuple[str, ...]] = ('SoleOwner',)


class SoleOwner:
    """
    An object that owns a group, a read handle, or a write handle of the library, and frees it when it goes.

    A copy, or what a pickle makes, would hold the same address and free it a second time, while the other still reads it.
    """

    # Not final, since each class of this kind adds its own.
    __slots__: ClassVar[tuple[str, ...]] = ()

    @override
    def __reduce__(self) -> NoReturn:
        """
        Refuse to be copied or pickled, both of which ask this how to make the object again.

        Raises:
            TypeError: Always.

        """
        message: Final[str] = f'cannot copy or pickle an {type(self).__name__}, which owns memory of the library'
        raise TypeError(message)
