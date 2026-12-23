# Feature specification: Fix PR #30 `gix` build breaks and `cargo audit` findings

**Issue:** QQ-39 (`PR #30` on `qqiao/teemiao`)

**Status:** In progress (approved at `6111f6b`; `T004` added per `QQ-39` comment `01a2a275-00b8-7bdc-86e2-dd6f1c4a4577`)

**Date:** 2026-12-23

**Overall branch:** `dependabot/cargo/gix-0.90.0` (baseline `05c5f945f748a92ce707a77477811360ff615c0b`, base `main` at `64c2ffbe3b52fe8e5de790d6ecb21d79452174e2`, version `0.2.4`)

## Objective

Resolve all four failing GitHub Actions checks in `.github/workflows/rust.yml` (`build` on `ubuntu-latest`, `macos-latest`, `windows-latest`, and `audit`) on `dependabot/cargo/gix-0.90.0` cleanly without weakening `CONSTRAINTS.md` or `cargo audit --deny warnings`, per Qian Qiao's confirmed choices (`full_clean_fix` and `commit_spec_docs` in `QQ-39` comment `01a2a24b-b8c4-790e-a796-4cb388482782`).

## Surface assumptions

1. Upgrading `gix` from `0.90.0` to `0.91.0` in `Cargo.toml` and `Cargo.lock` moves `gix-hash` (`0.29.0`) to `faster-hex 2.0+` and eliminates `heapless 0.8.0` (`RUSTSEC-2026-0574`–`0582`). `gix 0.91.0` sets MSRV to Rust `1.95`, satisfied by GitHub Actions runners and local Rust `1.100.0`.
2. Replacing the sole `chrono` call (`chrono::Utc::now().timestamp()` at `src/build_info/mod.rs:145`) with `std::time::SystemTime` and removing `chrono` from `Cargo.toml` eliminates `RUSTSEC-2026-0543` (`chrono` unmaintained) and transitive yanked `pin-project-lite 0.2.17`.
3. Refreshing `Cargo.lock` updates `serde_json` to `>= 1.0.157` (resolving `RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, and `RUSTSEC-2026-0659`) and updates `serde`, `serde_core`, and `serde_derive` off yanked `1.0.229`.
4. Package version stays `0.2.4`. Existing CLI syntax, JSON output schema (`revision`, `build_time`), exit-code semantics, and `en` / `zh-CN` localization remain unchanged.

## Tech stack

- Rust 2024 edition (`rustc >= 1.95` required by `gix 0.91.0`)
- Key dependencies: `gix = "0.91.0"`, `clap = { version = "4.6.0", features = ["derive"] }`, `clap-verbosity-flag = "3.0.4"`, `env_logger = "0.11.10"`, `log = "0.4.29"`, `rust-i18n = "4.2.4"`, `serde = { version = "1.0.228", features = ["derive"] }`, `serde_json = "1.0.149"`, `thiserror = "2.0.18"`
- Removed dependency: `chrono`

## Commands

- Format: `cargo fmt --check`
- Lint: `cargo clippy --locked --all-targets -- -D warnings`
- Build: `cargo build --locked --verbose`
- Test: `cargo test --locked --verbose`
- Audit: `cargo audit --deny warnings` (using `cargo-audit 0.23.0`)
- Patch hygiene: `git diff --check`

## Project structure

- `Cargo.toml`, `Cargo.lock` — manifest and locked dependency graph
- `src/build_info/mod.rs` — `BuildInfoError`, `BuildInfoCommand`, `BuildInfo`, and `unix_timestamp_secs`
- `src/agents/mod.rs` — `is_status_interrupted` Windows Clippy compatibility (`FR-006` only)
- `tests/` — integration tests (optional `tests/build_info_cli.rs` if CLI-level coverage is added)
- `docs/cli.md` — `teemiao build-info` JSON schema documentation
- `CONTRIBUTING.md` — contributor overview (`src/build_info/mod.rs` summary and Rust MSRV note)
- `spec/pr-30-gix-audit-fix/` — this specification, implementation plan, and task breakdown

## Code style

```rust
use std::time::{SystemTime, UNIX_EPOCH};

/// Errors that can occur while generating build information.
#[derive(Debug, Error)]
pub enum BuildInfoError {
    /// An error occurred while opening the repository.
    #[error("Failed to open repository: {0}")]
    OpenRepository(gix::Error),

    /// An error occurred while finding the reference.
    #[error("Failed to find reference: {0}")]
    FindReference(gix::Error),

    /// An error occurred while shortening the revision.
    #[error("Failed to get short revision: {0}")]
    ShortenRevision(gix::Error),

    /// The current system time could not be represented as a Unix timestamp.
    #[error("System time out of range for Unix timestamp")]
    SystemTimeOutOfRange,
    // Existing variants HeadIdNotFound, WriteOutput, and Serialize unchanged.
}

fn unix_timestamp_secs(now: SystemTime) -> Result<i64, BuildInfoError> {
    match now.duration_since(UNIX_EPOCH) {
        Ok(dur) => i64::try_from(dur.as_secs()).map_err(|_| BuildInfoError::SystemTimeOutOfRange),
        Err(err) => {
            let dur = err.duration();
            let whole = i64::try_from(dur.as_secs())
                .map_err(|_| BuildInfoError::SystemTimeOutOfRange)?;
            let extra_sec = i64::from(dur.subsec_nanos() > 0);
            whole
                .checked_add(extra_sec)
                .and_then(i64::checked_neg)
                .ok_or(BuildInfoError::SystemTimeOutOfRange)
        }
    }
}

let repo = gix::open(&cwd).map_err(BuildInfoError::OpenRepository)?;
let head = repo.head().map_err(BuildInfoError::FindReference)?;
let revision = head
    .id()
    .ok_or(BuildInfoError::HeadIdNotFound)?
    .shorten()
    .map_err(BuildInfoError::ShortenRevision)?
    .to_string();
```

No `unwrap()`, no lossy `as i64` casts, and explicit `.map_err(...)` mapping because three `#[from] gix::Error` attributes would conflict.

## Requirements

- **FR-001 (`gix 0.91.0` compatibility in `src/build_info/mod.rs`):** Update `BuildInfoError::OpenRepository`, `FindReference`, and `ShortenRevision` to wrap `gix::Error` (replacing removed `gix::open::Error`, `gix::reference::find::existing::Error`, and `gix::id::shorten::Error`) and map `gix::open(&cwd)`, `repo.head()`, and `.shorten()` explicitly with `.map_err(...)`. Preserve exact variant names and `#[error(...)]` display prefixes (`Failed to open repository: {0}`, `Failed to find reference: {0}`, `Failed to get short revision: {0}`). Remove `#[allow(clippy::result_large_err)]` on `BuildInfoCommand::run` if strict Clippy passes without it.
- **FR-002 (Remove `chrono` via `std::time::SystemTime`):** Remove `chrono` from `Cargo.toml` and replace `chrono::Utc::now().timestamp()` in `src/build_info/mod.rs` with a deterministic pure helper `unix_timestamp_secs(now: SystemTime) -> Result<i64, BuildInfoError>` returning UTC Unix epoch seconds as `i64` (flooring sub-second pre-epoch durations to match `chrono::DateTime::timestamp()`, and returning additive `BuildInfoError::SystemTimeOutOfRange` on overflow).
- **FR-003 (Clean `Cargo.lock` & `cargo audit --deny warnings`):** Bump `gix` to `"0.91.0"` in `Cargo.toml` and update `Cargo.lock` so `heapless 0.8.0`, `chrono 0.4.45`, `pin-project-lite 0.2.17`, yanked `serde* 1.0.229`, and vulnerable `serde_json 1.0.154` are gone and `cargo audit --deny warnings` reports 0 vulnerabilities and 0 warnings without any advisory ignore file or workflow weakening.
- **FR-004 (Regression tests for `build-info`):** Add unit tests for `unix_timestamp_secs` (epoch, post-epoch, pre-epoch exact, pre-epoch fractional) and unit or integration tests exercising `BuildInfoCommand::run` in disposable temporary Git repositories:
  - valid committed `HEAD` writes exact 2-field JSON `{revision, build_time}`
  - non-repo directory returns `BuildInfoError::OpenRepository`
  - unborn `HEAD` returns `BuildInfoError::HeadIdNotFound` or `BuildInfoError::FindReference`
  - missing parent directory returns `BuildInfoError::WriteOutput`
- **FR-005 (Documentation accuracy):** Update `docs/cli.md` (line 82: replace `chrono::Utc::now().timestamp()` with `std::time::SystemTime` description) and `CONTRIBUTING.md` (line 10: remove `chrono` from `src/build_info/mod.rs` summary; line 27: note Rust `>= 1.95` requirement from `gix 0.91.0`).
- **FR-006 (Windows strict Clippy compatibility in `src/agents/mod.rs`):** Refactor `is_status_interrupted` (`src/agents/mod.rs:1149-1161`) so `cargo clippy --locked --all-targets -- -D warnings` passes on `windows-latest` (Rust `1.100.0`) without `clippy::needless_bool` and without adding any `#[allow(...)]` lint suppression (preserving `CONSTRAINTS.md`). Preserve exact exit-code (`130 | 143`) and Unix signal (`2 | 15`) interruption semantics, and add unit tests covering `is_status_interrupted`.

## API and interface contracts

### External CLI and JSON contract

- Command: `teemiao build-info [FILE]` (default `./build_info.json`). Unchanged.
- JSON output: pretty-printed UTF-8 object containing exactly `revision` (`String`, shortened `HEAD` commit hash) and `build_time` (`i64`, UTC Unix timestamp in seconds). Unchanged.
- Exit codes and localization: `0` on success or runtime error (error printed to `stderr` via localized `errors.build_info`). Unchanged.

### Internal Rust error contract (`BuildInfoError`)

| Variant | Payload | Display prefix | Change |
|---|---|---|---|
| `OpenRepository` | `gix::Error` | `Failed to open repository: {0}` | Payload updated from removed `gix::open::Error` |
| `FindReference` | `gix::Error` | `Failed to find reference: {0}` | Payload updated from removed `gix::reference::find::existing::Error` |
| `ShortenRevision` | `gix::Error` | `Failed to get short revision: {0}` | Payload updated from removed `gix::id::shorten::Error` |
| `HeadIdNotFound` | unit | `Head ID not found` | Unchanged |
| `WriteOutput` | `#[from] std::io::Error` | `Failed to write to output file: {0}` | Unchanged |
| `Serialize` | `#[from] serde_json::Error` | `Failed to serialize build info: {0}` | Unchanged |
| `SystemTimeOutOfRange` | unit | `System time out of range for Unix timestamp` | Additive (handles pre-/post-epoch overflow without panic) |

### Dependency and CI contract

- `.github/workflows/rust.yml` remains unmodified.
- No `.cargo/audit.toml` or advisory suppressions are introduced.
- `cargo audit --deny warnings` remains strict against `Cargo.lock`.

## Testing strategy

- Follow `test-driven-development`: add failing unit/integration tests for `unix_timestamp_secs` and `BuildInfoCommand::run` before finalizing the production change where practical, and report RED/GREEN outputs.
- Use disposable temporary directories and isolated Git environment variables (`GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=/dev/null`, explicit `GIT_AUTHOR_NAME`/`GIT_AUTHOR_EMAIL`/`GIT_AUTHOR_DATE` and `GIT_COMMITTER_NAME`/`GIT_COMMITTER_EMAIL`/`GIT_COMMITTER_DATE`) so tests are deterministic and portable across Linux, macOS, and Windows.
- Never mutate the developer's repository, global Git config, or installed agents.
- Note on current working directory: if testing `BuildInfoCommand::run` via `std::env::set_current_dir`, run as a subprocess (`Command::new(env!("CARGO_BIN_EXE_teemiao"))`) with `.current_dir(...)` to avoid process-wide cwd races across parallel tests.

## Boundaries

- **Always:** Inherit `CONSTRAINTS.md`; preserve CLI output/schema/localization; keep diffs minimal and strictly scoped to the assigned task files; run full verification commands before submitting.
- **Ask first:** Modifying `.github/workflows/rust.yml`, adding new dependencies, suppressing any lint or audit advisory, changing `teemiao build-info` exit-code semantics, or expanding scope beyond `QQ-39`.
- **Never:** Weaken `CONSTRAINTS.md`, commit secrets, edit `Cargo.lock` by hand, remove/ignore existing tests, or modify unrelated modules (`src/agents/` outside the targeted `is_status_interrupted` fix in `FR-006`, `locales/`, `config-template`).

## Success criteria

- [ ] `gix = "0.91.0"` is set and `chrono` is removed in `Cargo.toml`.
- [ ] `BuildInfoError` wraps `gix::Error` for all three `gix` variants with explicit `.map_err(...)` calls and includes additive `SystemTimeOutOfRange`.
- [ ] `unix_timestamp_secs` computes UTC Unix epoch seconds safely with pre-epoch floor semantics.
- [ ] `Cargo.lock` contains no `heapless 0.8.0`, no `chrono`, no `pin-project-lite 0.2.17`, no yanked `serde* 1.0.229`, and no vulnerable `serde_json 1.0.154`.
- [ ] Regression tests for `unix_timestamp_secs` and `build-info` pass.
- [ ] `docs/cli.md` and `CONTRIBUTING.md` accurately reflect `std::time::SystemTime` and Rust `>= 1.95` (`gix 0.91.0`).
- [ ] `is_status_interrupted` in `src/agents/mod.rs` passes strict Clippy on both Unix and Windows with zero `#[allow(...)]` suppressions and has unit test coverage (`FR-006`).
- [ ] `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked`, `cargo test --locked`, `cargo audit --deny warnings`, and `git diff --check` all pass with zero warnings/vulnerabilities.
- [ ] All 4 GitHub Actions checks on PR #30 (`build (ubuntu-latest)`, `build (macos-latest)`, `build (windows-latest)`, `audit`) finish and pass **before** moving `QQ-39` to `in_review` and reporting ready to Qian Qiao.

## Out of scope (deferred)

- Bumping `teemiao` package version beyond `0.2.4` — PR #30 is a dependency/CI fix on the existing patch release.
- Changing `teemiao build-info` to exit non-zero on runtime errors — documented existing behavior; requires separate breaking-change decision.
- Modifying `teemiao agents` (except the targeted `is_status_interrupted` Windows Clippy fix authorized by `FR-006`) or `teemiao config-template` — unrelated to PR #30 failures.
- Editing `.github/workflows/rust.yml` or `CONSTRAINTS.md` — CI and quality gates remain untouched.

## Open questions

None (scope confirmed in `QQ-39` comment `01a2a24b-b8c4-790e-a796-4cb388482782`).
