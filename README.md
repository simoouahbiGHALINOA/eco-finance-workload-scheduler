# eco-finance-workload-scheduler

A deterministic scheduler for recurring portfolio operations jobs.

## What it does

The Rust `schedule` function validates job and portfolio identifiers, timestamps, duplicate IDs, and a positive capacity limit. It selects active jobs whose due epoch is at or before the supplied reference time, ordering them by earliest due time, descending priority, then job ID. It also reports how many due jobs were deferred, how many are waiting for a future time, and how many are inactive.

Supported task labels model position reconciliation, cash snapshot refresh, statement preparation, and import validation. The scheduler only plans operational jobs; it does not submit trades or move funds. Sample jobs are synthetic.

## Run and validate

```powershell
cargo run
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

See [architecture](docs/architecture.md) and the [project overview](docs/index.html).
