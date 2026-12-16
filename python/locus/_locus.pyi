from _typeshed import SupportsGetItem

__all__ = ["cli", "version"]

def cli(argv: SupportsGetItem[int, str]) -> int:
    """
    Run the Locus command-line interface.
    """

def version() -> str:
    """
    Return the version of the compiled Locus core.
    """
