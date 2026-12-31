# MOCOD

**Mobile Operat COD** is a mobile-first, AI-assisted development workflow. Project instructions can be sent from a phone; GitHub stores the source, GitHub Actions runs checks and cloud builds, and workflow artifacts can be downloaded to a device.

## Architecture

MOCOD uses a hybrid design:

- **Rust** is the trusted host for process management, permissions, platform integration, IPC, and recovery.
- **BLOOD** is planned as an isolated logic worker after its compiler and runtime contract are verified.
- **JSON Lines** is the initial versioned communication boundary.

See [ARCHITECTURE.md](ARCHITECTURE.md) and [docs/BLOOD_INTEGRATION.md](docs/BLOOD_INTEGRATION.md).

## Current status

The initial Rust workspace and protocol/host prototype are in place. BLOOD execution is intentionally not enabled yet; the integration must pass the documented verification gate first.

## Build and test

Requires a stable Rust toolchain:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p mocod-host
```

## License

MIT
