import pytest

from locus._locus.geometry import Point
from locus._locus.timeline import Easing, Tween


def test_args():
    Tween(0.0, 1.0, duration=1.0, easing=Easing.Linear)
    with pytest.raises(TypeError):
        Tween(from_=0.0, to=1.0)  # ty: ignore[positional-only-parameter-as-kwarg]
    with pytest.raises(TypeError):
        Tween(0.0, 1.0, 0.0)  # ty: ignore[too-many-positional-arguments]


def test_defaults():
    tween = Tween(0.0, 1.0)
    assert tween.duration == 1.0
    assert tween.easing == Easing.Linear


def test_ints():
    assert Tween(0, 10).value_at(1) == 10


def test_easing_enum():
    assert Easing.In == Easing.In
    assert Easing.In != Easing.Out


@pytest.mark.parametrize(
    ("easing", "expected"),
    [
        (Easing.Linear, [0.0, 0.5, 1.0]),
        (Easing.In, [0.0, 0.25, 1.0]),
        (Easing.Out, [0.0, 0.75, 1.0]),
        (Easing.InOut, [0.0, 0.5, 1.0]),
    ],
)
def test_easings(easing, expected):
    tween = Tween(0.0, 1.0, easing=easing)
    assert tween.value_at(0.0) == pytest.approx(expected[0])
    assert tween.value_at(0.5) == pytest.approx(expected[1])
    assert tween.value_at(1.0) == pytest.approx(expected[2])


def test_point_tween():
    a = Point(5.0, 3.0)
    b = Point(10.0, 7.0)
    m = Point(7.5, 5.0)
    tween = Tween(a, b)
    assert tween.value_at(0.0) == pytest.approx(a)
    assert tween.value_at(0.5) == pytest.approx(m)
    assert tween.value_at(1.0) == pytest.approx(b)


def test_tween_with_different_value_types_fails():
    with pytest.raises(TypeError):
        Tween(Point(0.0, 0.0), 0.0)  # ty: ignore[invalid-argument-type]
