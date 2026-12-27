from _typeshed import SupportsGetItem

from . import geometry as geometry
from . import timeline as timeline

__all__ = ["cli", "geometry", "timeline", "version"]

def cli(argv: SupportsGetItem[int, str]) -> int:
    """
    Run the Locus command-line interface.
    """

def version() -> str:
    """
    Return the version of the compiled Locus core.
    """
