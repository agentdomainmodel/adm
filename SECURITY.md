# Security Policy

## Supported Versions

`adm` is currently in pre-1.0 (`0.x`) development. Security fixes are applied to the latest minor release line:

| Version | Supported |
|---|---|
| `0.3.x` | Yes |
| `< 0.3.0` | No |

## Reporting a Vulnerability

Please do **not** report security vulnerabilities through public GitHub issues.

Instead, report them privately via either:

1. **GitHub Security Advisories (preferred)**: https://github.com/agentdomainmodel/adm/security/advisories/new
2. **Email**: `myeongjoon8848@gmail.com` with the subject `[adm security] <short summary>`

Please include:
- The affected `adm --version` and platform/OS.
- Minimal reproduction steps, a sample `.adm/model.adm` or instance payload, and the observed vs. expected behavior.
- Any known impact (e.g., symlink traversal, command execution, denial of service, data loss).

You can expect an initial acknowledgment within 3 business days and coordinated disclosure once a fix is ready.

## Security Model & Trust Boundaries

`adm` is a local-first engine with **no network access, no telemetry, and no self-update mechanism**. Understanding its explicit trust boundaries helps users and host integrators deploy it safely:

### 1. Local Command Execution (`run` and `external` `op`)
- Declared `run` activities and `external` repository `op` commands execute local processes directly via OS process spawn (arguments are split without invoking a shell—no shell expansion, pipes, or redirection).
- Even without shell expansion, a malicious `.adm/model.adm` can declare arbitrary local executables in `run` or `op`. **Treat untrusted `.adm` models the same way you treat untrusted repositories (`Makefile`, `package.json` scripts, `.git` hooks).**
- Do not invoke `adm run` or `adm check --check-external` on an untrusted model without inspecting `.adm/model.adm` or applying host-level sandboxing/approval policies.
- Captured executions (`adm run --json`, `adm serve` `run`, `op get`) enforce a 30-second timeout, a 1 MiB `stdout` cap, and a 1 MiB `stderr` cap with bounded draining.

### 2. Filesystem & Symbolic Link Boundaries
- `adm` never follows symbolic links inside closed places (`adm_instances/`, custom `repository` `path` directories/files, or symlinked ancestors). Symlinks fail `adm check` (`undeclared-entry`), block `adm export`, are skipped with `unreadable_places` on read/search, and are never overwritten by `adm import`.
- `adm import` stages writes in `0700` temporary directories, preserves existing `jsonl` file permissions, detects concurrent modifications, and rolls back on failure.

### 3. Input Safety Limits
To prevent stack overflows, YAML bombs, and memory exhaustion on untrusted inputs, `adm` enforces normative safety limits (see [`docs/spec/index.md`](docs/spec/index.md#4-global-input-safety-limits)):
- `MAX_DEPTH = 128` nesting levels across `.adm`, YAML, and JSON inputs
- `MAX_ALIAS_NODES = 100,000` expanded YAML alias nodes per file
- `MAX_MESSAGE_BYTES = 64 MiB` per `adm serve` JSON-RPC message body
