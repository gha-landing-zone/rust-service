# Rust Service

A minimal Axum HTTP service used to exercise the shared composite GitHub Action in this organization.

## Endpoints

| Method | Path      | Response                 |
|--------|-----------|---------------------------|
| GET    | `/`       | `Hello, World!`          |
| GET    | `/health` | `{ "status": "ok" }`    |

## Project structure

```
hello_world_rust/
├── src/
│   ├── lib.rs          # `app()` builds the Router — no server start
│   └── main.rs         # Binary entry point — binds TcpListener, calls axum::serve
├── tests/
│   └── integration_test.rs   # reqwest-based tests against an ephemeral port
├── Cargo.toml
├── rustfmt.toml
└── .github/workflows/
    └── ci.yml           # Calls your shared composite action
```

Unlike the Node/Python services, Rust's `reqwest` is a real HTTP client rather than an in-process
test harness, so the integration tests **do** bind a real (OS-assigned, ephemeral) port per test via
`TcpListener::bind("127.0.0.1:0")`. The `app()` function in `lib.rs` is what's reused — it's a pure
`Router` builder with no I/O of its own, so both `main.rs` and the tests can construct fresh router
instances.

## Running locally

```bash
cargo run                  # serves on :8080 by default
PORT=3000 cargo run        # custom port
```

## Tests & linting

```bash
cargo test                 # 3 integration tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Note on Cargo.lock

This is a binary crate, so convention is to commit `Cargo.lock` for reproducible builds.
It isn't included here since it wasn't generated in this environment — run `cargo build` locally
once and commit the resulting `Cargo.lock`.
