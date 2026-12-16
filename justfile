dev:
    uv run maturin develop --uv --generate-stubs
    uv run ruff format python/locus/_locus.pyi
    uv run ruff check --fix python/locus/_locus.pyi

check:
    cargo clippy --all-targets -- -D warnings
    cargo fmt --check
    cargo test
    uv run ruff check
    uv run ruff format --check
    uv run ty check
    uv run pytest
