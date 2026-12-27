from typing import Final, Generic, SupportsFloat, SupportsIndex, TypeVar, final

from .geometry import Point

_T = TypeVar("_T", float, Point)

__all__ = ["Easing", "Timeline", "Tween"]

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
class Timeline:
    """
    Tweens laid out in time.
    """
    def __new__(cls, /) -> Timeline:
        """
        An empty timeline.
        """
    def add_at(self, /, start: SupportsFloat | SupportsIndex, tween: Tween) -> None:
        """
        Add `tween` to the timeline starting at time `start`.
        """
    def end(self, /) -> float:
        """
        When the last tween finishes, in seconds.
        """
    def then(self, /, tween: Tween) -> None:
        """
        Add `tween` to the end of the timeline.
        """
    def values_at(self, /, t: SupportsFloat | SupportsIndex) -> list[float | Point]:
        """
        The value of every tween at time `t`, in the order they were added.
        """

@final
class Tween(Generic[_T]):
    """
    A value that moves from `from_` to `to` over `duration` seconds.
    """
    def __new__(
        cls,
        from_: _T,
        to: _T,
        /,
        *,
        duration: SupportsFloat | SupportsIndex = 1.0,
        easing: Easing = ...,
    ) -> Tween[_T]: ...
    def __eq__(self, value: object, /) -> bool: ...
    def __ne__(self, value: object, /) -> bool: ...
    @property
    def from_(self, /) -> _T:
        """
        Initial value.
        """
    @property
    def to(self, /) -> _T:
        """
        Final value.
        """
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
    def value_at(self, /, t: SupportsFloat | SupportsIndex) -> _T:
        """
        The tween's value after `t` seconds.
        """
