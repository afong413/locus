dev:
    uv run maturin develop --uv --generate-stubs
    uv run scripts/merge_stubs.py python/locus/_locus stubs/locus/_locus locus
    uv run ruff format python/locus/_locus
    uv run ruff check --fix python/locus/_locus

check: dev
    cargo clippy --all-targets -- -D warnings
    cargo clippy -p locus-core --all-targets -- -D warnings
    cargo fmt --check
    cargo test
    cargo test -p locus-core
    uv run ruff check
    uv run ruff format --check
    uv run ty check
    uv run pytest
