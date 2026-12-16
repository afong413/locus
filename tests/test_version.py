from importlib.metadata import version as dist_version

import locus


def test_version_is_exposed() -> None:
    assert locus.__version__ == locus.version() == dist_version("locus")
    assert locus.__version__.count(".") == 2
