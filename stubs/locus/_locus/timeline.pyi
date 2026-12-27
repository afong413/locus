from typing import Generic, SupportsFloat, SupportsIndex, TypeVar, final

from locus._locus.geometry import Point
from locus._locus.timeline import Easing

_T = TypeVar("_T", float, Point)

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
