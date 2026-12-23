from typing import Final, SupportsFloat, SupportsIndex, final

from _typeshed import SupportsGetItem

__all__ = ["Easing", "Tween", "cli", "version"]

@final
class Easing:
    """
    How a tween's progress speeds up and slows down.
    """

    In: Final[Easing]
    """
    Starts slow, ends fast.
    """
    InOut: Final[Easing]
    """
    Slow at both ends.
    """
    Linear: Final[Easing]
    """
    Constant speed.
    """
    Out: Final[Easing]
    """
    Starts fast, ends slow.
    """
    def __eq__(self, value: object, /) -> bool: ...
    def __int__(self, /) -> int: ...
    def __ne__(self, value: object, /) -> bool: ...
    def __repr__(self, /) -> str: ...

@final
class Tween:
    """
    A value that moves from `from` to `to` over `duration` seconds, starting
    at time `start`.
    """
    def __eq__(self, value: object, /) -> bool: ...
    def __ne__(self, value: object, /) -> bool: ...
    def __new__(
        cls,
        from_: SupportsFloat | SupportsIndex,
        to: SupportsFloat | SupportsIndex,
        /,
        *,
        start: SupportsFloat | SupportsIndex = 0.0,
        duration: SupportsFloat | SupportsIndex = 1.0,
        easing: Easing = ...,
    ) -> Tween: ...
    @property
    def duration(self, /) -> float:
        """
        Duration, in seconds.
        """
    @property
    def easing(self, /) -> Easing:
        """
        Easing method.
        """
    @property
    def from_(self, /) -> float:
        """
        Initial value.
        """
    @property
    def start(self, /) -> float:
        """
        Starting time, in seconds.
        """
    @property
    def to(self, /) -> float:
        """
        Final value.
        """
    def value_at(self, /, t: SupportsFloat | SupportsIndex) -> float:
        """
        The tween's value at time `t` seconds.
        """

def cli(argv: SupportsGetItem[int, str]) -> int:
    """
    Run the Locus command-line interface.
    """

def version() -> str:
    """
    Return the version of the compiled Locus core.
    """
