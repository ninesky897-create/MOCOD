# MOCOD Architecture

## Project goal

MOCOD (Mobile Operat COD) is a mobile-first development workflow. The user can describe changes from a phone, keep source code in GitHub, run checks and cloud builds with GitHub Actions, and download generated artifacts.

## Architecture decision

MOCOD uses a hybrid Rust + BLOOD design.

- **Rust host:** trusted application boundary and production runtime.
- **BLOOD worker:** isolated logic engine, integrated only after its compiler, language version, package format, and runtime contract are verified.
- **IPC:** versioned JSON Lines over stdin/stdout for the first integration. Do not introduce FFI until BLOOD ABI, ownership, and buffer-lifetime guarantees are verified.

## Trust boundaries

The Rust host owns process lifecycle, IPC framing and validation, permissions, filesystem and OS adapters, timeouts, resource limits, logs, and recovery.

The BLOOD worker receives only normalized, minimum-required input. It performs deterministic computation and returns structured data. Worker output is never treated as shell commands or trusted instructions.

The worker must not receive unrestricted filesystem, process, network, or credential access.

## Initial protocol requirements

- Include protocol version, request ID, module, operation, and bounded payload.
- Reject unsupported versions and unknown operations.
- Enforce input and output size limits.
- Apply execution timeouts.
- Treat malformed output, worker crashes, and timeouts as recoverable worker failures.
- Keep the host alive when a worker fails.

## Module responsibility

| Area | Rust host | BLOOD worker |
|---|---|---|
| Search | Indexing, storage, access control | Fuzzy ranking |
| Crawler | Network policy, timeouts, response limits | Pure HTML/text extraction |
| Window manager | Platform APIs and window operations | Pure tiling/layout calculations |
| Pulse | Event collection and notifications | State classification and alert rules |

## Platform strategy

Start with a portable Rust core and Linux-first adapters. Add Windows adapters later. Keep platform-specific APIs outside the core protocol and business logic.

## CI and delivery

GitHub Actions should run formatting, linting, tests, and later platform builds. Workflows should use least-privilege permissions. Build artifacts should be downloadable from workflow runs.

## BLOOD integration gate

BLOOD is treated as pre-alpha until its official documentation and installed compiler confirm the required behavior. Do not guess BLOOD syntax, package manifests, or ABI details. Keep the worker integration behind a small adapter until verified.

Do not use BLOOD for cryptography, TLS, password storage, or secrets handling.

## Milestones

1. Establish Rust workspace and protocol tests.
2. Add a minimal host executable and CI.
3. Verify the official BLOOD compiler and language contract.
4. Implement a small isolated BLOOD worker.
5. Add bounded IPC, failure handling, and integration tests.
6. Add mobile-friendly build and artifact delivery workflows.
