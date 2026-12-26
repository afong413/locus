import pytest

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
