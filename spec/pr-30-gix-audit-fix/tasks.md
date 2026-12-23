# Tasks: Fix PR #30 `gix` build breaks and `cargo audit` findings

**Issue:** QQ-39 (`PR #30` on `qqiao/teemiao`). Leader owns `spec/pr-30-gix-audit-fix/`; coders implement approved tasks on isolated branches from `dependabot/cargo/gix-0.90.0` and submit branch + full head SHA for Leader review and merge.

---

## Task T001: Approve specification, plan, and task breakdown

**Owner:** Qian Qiao (Reviewer)

**Description:** Review [`spec.md`](spec.md), [`plan.md`](plan.md), and this task breakdown for requirements accuracy, `BuildInfoError` / CLI contracts, acceptance criteria, task sizing, and parallel dependency structure.

**Acceptance criteria:**
- [x] Explicit approval of the exact commit SHA recorded on `QQ-39` (or requested revisions addressed and re-approved) before any coder task is dispatched.

**Verification:**
- [x] Approval comment (`01a2a24f-1df0-7857-983d-c06e2c4c7e06`) and approved spec commit SHA (`6111f6bd974d6a4723b94bf0e7d2b4955f94b126`) recorded on `QQ-39`.

**Dependencies:** None

**Files likely touched:**
- `spec/pr-30-gix-audit-fix/spec.md`
- `spec/pr-30-gix-audit-fix/plan.md`
- `spec/pr-30-gix-audit-fix/tasks.md`

**Estimated scope:** Small (review only)

---

## Task T002: Upgrade `gix` to `0.91.0`, adapt `BuildInfoError`, replace `chrono` with `std::time::SystemTime`, refresh `Cargo.lock`, and add `build-info` tests

**Owner:** Coder (eligible in Wave 1 — parallel with `T003`)

**Description:** Using `test-driven-development`, `security-and-hardening`, and `performance-optimization`, bump `gix` to `"0.91.0"` and remove `chrono` in `Cargo.toml`, update `BuildInfoError` (`OpenRepository`, `FindReference`, `ShortenRevision`) in `src/build_info/mod.rs` to hold `gix::Error` with explicit `.map_err(...)` calls and add additive `SystemTimeOutOfRange`, replace `chrono::Utc::now().timestamp()` with a checked pure helper `unix_timestamp_secs(now: SystemTime) -> Result<i64, BuildInfoError>`, remove `#[allow(clippy::result_large_err)]` on `BuildInfoCommand::run` if strict Clippy passes without it, refresh `Cargo.lock` so `serde_json` (`>= 1.0.157`), `serde*` (non-yanked), `gix 0.91.0` (dropping `heapless 0.8.0`), and `chrono` removal (dropping `pin-project-lite 0.2.17`) leave zero `cargo audit --deny warnings` findings, and add focused unit/integration tests for `unix_timestamp_secs` and `build-info`. Do **not** modify `docs/cli.md`, `CONTRIBUTING.md`, `.github/workflows/rust.yml`, `CONSTRAINTS.md`, or unrelated modules.

**Status:** Integrated (`03ba9541da2d3006dae165acebdde8932e9beb5c` → `ea9789a7f20f5c056c2f7a9395545ca49e76ca85`)

**Acceptance criteria:**
- [x] `Cargo.toml` sets `gix = "0.91.0"`, removes `chrono`, and leaves `teemiao` version at `0.2.4`; `Cargo.lock` has no `heapless 0.8.0`, no `chrono 0.4.45`, no `pin-project-lite 0.2.17`, no yanked `serde* 1.0.229`, and no vulnerable `serde_json 1.0.154`.
- [x] `src/build_info/mod.rs` adapts `BuildInfoError::{OpenRepository, FindReference, ShortenRevision}` to `gix::Error` with preserved variant names and display prefixes, adds `BuildInfoError::SystemTimeOutOfRange`, and implements `unix_timestamp_secs` with checked arithmetic and pre-epoch floor semantics.
- [x] Regression tests cover `unix_timestamp_secs` (epoch, post-epoch, pre-epoch exact, pre-epoch fractional) and `build-info` in disposable temporary Git repos (valid committed `HEAD` writes exact 2-field `{revision, build_time}` JSON; non-repo directory reports `Failed to open repository`; unborn `HEAD` reports `Head ID not found` or `Failed to find reference`; missing parent directory reports `Failed to write to output file`).
- [x] Zero lint suppressions added, zero audit ignores added, and zero unrelated files changed.

**Verification:**
- [x] `cargo fmt --check`
- [x] `cargo clippy --locked --all-targets -- -D warnings` (passed on Ubuntu & macOS; Windows exposed pre-existing `src/agents/mod.rs:1150` `clippy::needless_bool` tracked in `T004`)
- [x] `cargo build --locked --verbose`
- [x] `cargo test --locked --verbose`
- [x] `cargo audit --deny warnings` (passed in CI run `51308762756`)
- [x] `git diff --check`

**Dependencies:** `T001`

**Files likely touched:**
- `Cargo.toml`
- `Cargo.lock`
- `src/build_info/mod.rs`
- `tests/build_info_cli.rs` (optional, recommended for subprocess cwd isolation)

**Estimated scope:** Small–Medium (3–4 files)

---

## Task T003: Update `docs/cli.md` and `CONTRIBUTING.md` for `std::time::SystemTime` and `gix 0.91.0` MSRV

**Owner:** Coder (eligible in Wave 1 — parallel with `T002`)

**Description:** Update `docs/cli.md` (line 82: replace `chrono::Utc::now().timestamp()` with the `std::time::SystemTime` Unix-timestamp description matching `spec.md`) and `CONTRIBUTING.md` (line 10: remove `chrono` from the `src/build_info/mod.rs` summary; line 27: document that `gix 0.91.0` requires Rust `>= 1.95` in addition to `edition = "2024"`). Do **not** modify `Cargo.toml`, `Cargo.lock`, `src/`, `tests/`, or any other files.

**Status:** Integrated (`31753e8e233351f4e227a4b3c36e84d69144c9c4`)

**Acceptance criteria:**
- [x] `docs/cli.md` no longer references `chrono::Utc::now().timestamp()` and accurately describes UTC Unix epoch seconds from `std::time::SystemTime`.
- [x] `CONTRIBUTING.md` no longer lists `chrono` under `src/build_info/mod.rs` and notes Rust `>= 1.95` (from `gix 0.91.0`).
- [x] No unrelated edits to other documentation files.

**Verification:**
- [x] `git diff --check`
- [x] `grep -n "chrono" docs/cli.md CONTRIBUTING.md` returns no stale matches.

**Dependencies:** `T001`

**Files likely touched:**
- `docs/cli.md`
- `CONTRIBUTING.md`

**Estimated scope:** Small (2 files)

---

## Task T004: Fix `clippy::needless_bool` on Windows in `src/agents/mod.rs` (`is_status_interrupted`)

**Owner:** Coder (`太阳`)

**Description:** Using `test-driven-development`, `security-and-hardening`, and `performance-optimization`, fix the `build (windows-latest)` CI failure from run `51308762756` (job `158502153819`): `cargo clippy --locked --all-targets -- -D warnings` (Rust `1.100.0`) fails at `src/agents/mod.rs:1150:5` with `clippy::needless_bool` because the `#[cfg(unix)]` signal block compiles out on Windows, leaving `if matches!(status.code(), Some(130 | 143)) { return true; } false`. Refactor `is_status_interrupted` (`src/agents/mod.rs:1149-1161`) with **zero `#[allow(...)]` suppressions** (preserving `CONSTRAINTS.md`):

```rust
fn is_status_interrupted(status: &std::process::ExitStatus) -> bool {
    let code_interrupted = matches!(status.code(), Some(130 | 143));
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        code_interrupted || matches!(status.signal(), Some(2 | 15))
    }
    #[cfg(not(unix))]
    {
        code_interrupted
    }
}
```

Add focused unit tests in `src/agents/mod.rs` verifying `is_status_interrupted` for exit codes `0`, `1`, `130`, `143` (on Unix and Windows via `ExitStatusExt::from_raw`, self-checking `status.code()`) and signals `2`, `15`, `9` (on `#[cfg(unix)]`, self-checking `status.signal()`). Do **not** modify any file other than `src/agents/mod.rs`.

**Acceptance criteria:**
- [ ] `is_status_interrupted` compiles cleanly under `cargo clippy --locked --all-targets -- -D warnings` on both Unix and Windows with zero `#[allow(...)]` suppressions.
- [ ] Preserves identical semantics: returns `true` for exit codes `130` or `143` on all platforms, and for signals `2` (`SIGINT`) or `15` (`SIGTERM`) on Unix; `false` otherwise.
- [ ] Focused unit tests in `src/agents/mod.rs` verify `is_status_interrupted` for exit codes `0`, `1`, `130`, `143` (on Unix and Windows via `ExitStatusExt::from_raw`, self-checking `status.code()`) and signals `2`, `15`, `9` (on `#[cfg(unix)]`, self-checking `status.signal()`).
- [ ] Only `src/agents/mod.rs` is modified; no unrelated files touched.

**Verification:**
- [ ] `cargo fmt --check`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`
- [ ] `cargo build --locked --verbose`
- [ ] `cargo test --locked --verbose`
- [ ] `git diff --check`

**Dependencies:** `T002`, `T003` (follow-up from PR #30 CI run `51308762756`)

**Files likely touched:**
- `src/agents/mod.rs` ONLY

**Estimated scope:** Small (1 file)

---

## Checkpoint: Complete

- [x] `T002` and `T003` individually reviewed (`code-review-and-quality` + `doubt-driven-development`), approved at exact SHAs, merged sequentially into `dependabot/cargo/gix-0.90.0`, and coder branches cleaned up.
- [ ] `T004` reviewed (`code-review-and-quality` + `doubt-driven-development`), approved at exact SHA, merged into `dependabot/cargo/gix-0.90.0`, and coder branch cleaned up.
- [ ] Final local verification on the merged overall branch tip confirms formatting, strict Clippy, build, tests, `cargo audit --deny warnings`, and `git diff --check` pass.
- [ ] Final commit pushed to `origin/dependabot/cargo/gix-0.90.0`, and GitHub Actions workflow on PR #30 **finishes with all 4 checks passing** (`build (ubuntu-latest)`, `build (macos-latest)`, `build (windows-latest)`, `audit`).
- [ ] Only after all 4 GitHub Actions checks pass, move parent issue `QQ-39` to `in_review` and report to Qian Qiao.
