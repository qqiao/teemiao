# Implementation plan: Fix PR #30 `gix` build breaks and `cargo audit` findings

Source spec: [`spec.md`](spec.md)

**Issue:** QQ-39 (`PR #30` on `qqiao/teemiao`)

**Status:** In progress (`T002`–`T003` integrated; `T004` dispatched for Windows Clippy fix)

**Overall task branch:** `dependabot/cargo/gix-0.90.0` (baseline `05c5f945f748a92ce707a77477811360ff615c0b`)

**Tracking:** Single parent issue (`QQ-39`) and existing PR #30; task checklist in [`tasks.md`](tasks.md) and squad board in `QQ-39` description.

## Overview

All four GitHub Actions checks on `qqiao/teemiao#30` (run `50851029825`) fail for two distinct causes:

1. **Build failure (`ubuntu-latest`, `macos-latest`, `windows-latest`):** `gix 0.90.0` unified per-operation error types into `gix::Error`, breaking `src/build_info/mod.rs:29,33,37` (`gix::open::Error`, `gix::reference::find::existing::Error`, `gix::id::shorten::Error`).
2. **Audit failure (`cargo audit --deny warnings`):** `Cargo.lock` contains 3 vulnerabilities (`serde_json 1.0.154`), 4 yanked crates (`serde`/`serde_core`/`serde_derive 1.0.229`, `pin-project-lite 0.2.17`), 1 unmaintained crate (`chrono 0.4.45`), and 9 unsound advisories (`heapless 0.8.0` via `gix 0.90.0 -> gix-hash 0.28.1 -> faster-hex 0.10.1`).
3. **Windows Clippy failure (`build (windows-latest)`, run `51308762756`, job `158502153819`, commit `ea9789a7f20f5c056c2f7a9395545ca49e76ca85`):** Once the `gix` build errors were resolved, `cargo clippy --locked --all-targets -- -D warnings` (Rust `1.100.0`) failed at `src/agents/mod.rs:1150:5` with `clippy::needless_bool` inside `is_status_interrupted` because the `#[cfg(unix)]` signal check compiles out on Windows, leaving `if matches!(status.code(), Some(130 | 143)) { return true; } false`. (`audit`, `build (ubuntu-latest)`, and `build (macos-latest)` all passed.)

Per Reviewer decision in `QQ-39` (`full_clean_fix`, `commit_spec_docs`), this plan upgrades `gix` to `0.91.0`, adapts `BuildInfoError` to `gix::Error`, replaces `chrono` with `std::time::SystemTime`, refreshes affected `Cargo.lock` entries so strict `cargo audit --deny warnings` passes with zero ignores, adds focused `build-info` regression tests, and updates `docs/cli.md` and `CONTRIBUTING.md`.

## Architecture decisions

1. **Unified `gix::Error` with explicit `.map_err(...)` mapping:** Preserve `BuildInfoError`'s three variant names (`OpenRepository`, `FindReference`, `ShortenRevision`) and display messages while changing their payload to `gix::Error`, mapping `gix::open(&cwd)`, `repo.head()`, and `.shorten()` explicitly to avoid conflicting `#[from] gix::Error` derives.
2. **Pure `std::time::SystemTime` helper with exact floor semantics:** Extract `unix_timestamp_secs(now: SystemTime) -> Result<i64, BuildInfoError>` instead of inline `as i64` casts or `unwrap()`. Pre-epoch fractional durations round toward negative infinity to match `chrono::DateTime::timestamp()`, and overflows return `BuildInfoError::SystemTimeOutOfRange`.
3. **Full clean dependency remediation (zero advisory ignores):** Bump `gix` to `"0.91.0"` (drops `heapless 0.8.0` via `gix-hash 0.29.0 -> faster-hex 2.0+`), drop `chrono` (removes `chrono 0.4.45` and `pin-project-lite 0.2.17`), and run targeted `cargo update` for `serde_json` and `serde`/`serde_core`/`serde_derive` so `cargo audit --deny warnings` passes cleanly without modifying `.github/workflows/rust.yml`.
4. **Parallel Wave 1 slicing with zero file overlap:**
   - `T002` owns `Cargo.toml`, `Cargo.lock`, `src/build_info/mod.rs`, and `tests/build_info_cli.rs` (if added).
   - `T003` owns `docs/cli.md` and `CONTRIBUTING.md`.
   Both tasks run in parallel immediately after `T001` approval.
5. **Zero-suppression platform expression for `is_status_interrupted` (`T004`):** Bind `let code_interrupted = matches!(status.code(), Some(130 | 143));`, then return `code_interrupted || matches!(status.signal(), Some(2 | 15))` under `#[cfg(unix)]` and `code_interrupted` under `#[cfg(not(unix))]`. This satisfies `clippy::needless_bool` under `-D warnings` on both Unix and Windows with zero `#[allow(...)]` suppressions and identical runtime semantics.

## Dependency graph

```text
T001 (Reviewer approval of spec.md, plan.md, tasks.md)
  ├── T002 (gix 0.91.0, BuildInfoError, SystemTime, Cargo.lock, tests) [integrated]
  └── T003 (docs/cli.md and CONTRIBUTING.md updates) [integrated]
         └── T004 (Windows clippy::needless_bool fix in src/agents/mod.rs)
                └── Leader review, merge into dependabot/cargo/gix-0.90.0, push, wait for ALL 4 GitHub Actions checks to pass, report in_review
```

## Task list

Index of tasks tracked in [`tasks.md`](tasks.md):

### Phase 1: Approval
- `T001`: Approve specification, plan, and task breakdown (Owner: Qian Qiao)

### Checkpoint: Planning approved
- Explicit approval of the exact commit SHA recorded on `QQ-39`.

### Phase 2: Parallel implementation (Wave 1)
- `T002`: Upgrade `gix` to `0.91.0`, adapt `BuildInfoError`, replace `chrono` with `std::time::SystemTime`, refresh `Cargo.lock`, and add `build-info` tests (Owner: Coder `太阳`, integrated at `ea9789a7f20f5c056c2f7a9395545ca49e76ca85`)
- `T003`: Update `docs/cli.md` and `CONTRIBUTING.md` for `std::time::SystemTime` and `gix 0.91.0` MSRV (Owner: Coder `吗喽`, integrated at `31753e8e233351f4e227a4b3c36e84d69144c9c4`)

### Phase 3: Windows CI follow-up (`T004`)
- `T004`: Fix `clippy::needless_bool` on Windows in `src/agents/mod.rs` (`is_status_interrupted`) without lint suppressions + unit tests (Owner: Coder `太阳`)

### Checkpoint: Complete
- All tasks (`T002`, `T003`, `T004`) reviewed (`code-review-and-quality` + `doubt-driven-development`), merged one at a time into `dependabot/cargo/gix-0.90.0`, coder branches deleted.
- Full local verification passes on the final overall branch tip (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked`, `cargo test --locked`, `cargo audit --deny warnings`, `git diff --check`).
- Final commit pushed to `origin/dependabot/cargo/gix-0.90.0`, and GitHub Actions workflow on that exact SHA **finished with all 4 jobs passing** (`build (ubuntu-latest)`, `build (macos-latest)`, `build (windows-latest)`, `audit`).
- Parent issue `QQ-39` moved to `in_review` with PR #30 link and passing CI run details.

## Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| `gix 0.91.0` raises MSRV to Rust `1.95` | Med | CI runners and local env run Rust `1.100.0`; document MSRV `>= 1.95` in `CONTRIBUTING.md` (`T003`). |
| `gix 0.91.0` introduces unexpected API differences or new transitive audit warnings | Med | `T002` verifies `gix::open`, `repo.head()`, `.shorten()`, `cargo clippy`, `cargo test`, and `cargo audit --deny warnings` (with `cargo-audit 0.23.0`) before submission; report any new finding before ignoring anything. |
| `BuildInfoCommand::run` integration tests race on process cwd | Low | Run CLI binary in a subprocess via `CARGO_BIN_EXE_teemiao` with `.current_dir(...)` and isolated Git env vars (`GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=/dev/null`, explicit author/committer). |
| `Cargo.lock` refresh pulls unintended unrelated upgrades | Low | Use targeted `cargo update -p ...` calls (not blind `cargo update`) and review `Cargo.lock` diff during Leader review. |
| Pre-epoch or overflowing `SystemTime` causes panic or truncation | Low | Pure `unix_timestamp_secs` helper uses checked conversions and unit tests cover epoch, post-epoch, and pre-epoch exact/fractional inputs. |

## Open questions

None.
