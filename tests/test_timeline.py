import pytest

from locus._locus.geometry import Point
from locus._locus.timeline import Timeline, Tween


def test_empty_timeline():
    tl = Timeline()
    assert tl.values_at(0.0) == []
    assert tl.end() == pytest.approx(0.0)


def test_timeline_add_at():
    tl = Timeline()
    tl.add_at(0.5, Tween(5, 10, duration=2))
    assert tl.values_at(1.0) == pytest.approx([6.25])
    assert tl.end() == pytest.approx(2.5)


def test_timeline_then():
    tl = Timeline()
    tl.add_at(0.5, Tween(5, 10, duration=2))
    tl.then(Tween(0, 1))
    assert tl.values_at(3.0) == pytest.approx([10.0, 0.5])
    assert tl.end() == pytest.approx(3.5)


a = Point(5.0, 3.0)
b = Point(10.0, 7.0)
m = Point(7.5, 5.0)


@pytest.mark.parametrize(
    ("t", "expected"),
    [
        (0.0, [5.0, a]),
        (0.5, [10.0, m]),
        (1.0, [15.0, b]),
    ],
)
def test_timeline_with_tweens_with_different_value_types(t: float, expected: list):
    tl = Timeline()
    tl.then(Tween(5.0, 15.0))
    tl.add_at(0.0, Tween(a, b))

    values = tl.values_at(t)
    for v, e in zip(values, expected, strict=True):
        assert v == pytest.approx(e)
