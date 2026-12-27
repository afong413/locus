from typing import SupportsFloat, SupportsIndex, final

__all__ = ["Point"]

@final
class Point:
    """
    A position in space in a 2D scene.
    """
    def __eq__(self, value: object, /) -> bool: ...
    def __getitem__(self, index: SupportsIndex, /) -> float: ...
    def __len__(self, /) -> int: ...
    def __ne__(self, value: object, /) -> bool: ...
    def __new__(
        cls, /, x: SupportsFloat | SupportsIndex, y: SupportsFloat | SupportsIndex
    ) -> Point: ...
    @property
    def x(self, /) -> float:
        """
        Horizontal position.
        """
    @property
    def y(self, /) -> float:
        """
        Vertical position.
        """
