"""Entry point for the `locus` command and `python -m locus`."""

import sys

from ._locus import cli


def main() -> None:
    """Run the Locus command-line interface."""
    sys.exit(cli(sys.argv))


if __name__ == "__main__":
    main()
