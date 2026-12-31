# BLOOD Integration

BLOOD is the planned isolated logic worker for MOCOD. The project must verify the official compiler version, language syntax, package format, runtime behavior, and process invocation before adding executable BLOOD source.

## Current boundary

- Rust owns process lifecycle, permissions, IPC, limits, logging, and recovery.
- BLOOD receives normalized JSON input and returns structured JSON output.
- Start with JSON Lines over stdin/stdout.
- Do not introduce FFI until ABI, ownership, and buffer-lifetime guarantees are documented and tested.
- Worker output is data, never a command to execute.

## Verification checklist

- [ ] Install compiler from the official BLOOD documentation.
- [ ] Record compiler version in project documentation.
- [ ] Confirm the official project/package layout.
- [ ] Build and run a minimal official example.
- [ ] Confirm stdin/stdout behavior and error reporting.
- [ ] Add an integration test with message-size and timeout limits.

## Security exclusions

Do not use BLOOD for cryptography, TLS, password storage, or secret handling. Do not give the worker unrestricted filesystem, process, network, or credential access.

Official references:
- https://blood-lang.org/
- https://github.com/anomalyco/blood
- https://github.com/anomalyco/blood/tree/dev/docs
