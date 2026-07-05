fmt:
    cargo fmt

clippy:
    cargo clippy --all-targets -- -D warnings -W clippy::pedantic

test:
    cargo test --all-targets

ci: fmt clippy test