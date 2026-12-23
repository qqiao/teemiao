# Tasks: Fix PR #30 `gix` build breaks and `cargo audit` findings

**Issue:** QQ-39 (`PR #30` on `qqiao/teemiao`). Leader owns `spec/pr-30-gix-audit-fix/`; coders implement approved tasks on isolated branches from `dependabot/cargo/gix-0.90.0` and submit branch + full head SHA for Leader review and merge.

---

## Task T001: Approve specification, plan, and task breakdown

**Owner:** Qian Qiao (Reviewer)

**Description:** Review [`spec.md`](spec.md), [`plan.md`](plan.md), and this task breakdown for requirements accuracy, `BuildInfoError` / CLI contracts, acceptance criteria, task sizing, and parallel dependency structure.

**Acceptance criteria:**
- [ ] Explicit approval of the exact commit SHA recorded on `QQ-39` (or requested revisions addressed and re-approved) before any coder task is dispatched.

**Verification:**
- [ ] Approval comment and approved spec commit SHA recorded on `QQ-39`.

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

**Acceptance criteria:**
- [ ] `Cargo.toml` sets `gix = "0.91.0"`, removes `chrono`, and leaves `teemiao` version at `0.2.4`; `Cargo.lock` has no `heapless 0.8.0`, no `chrono 0.4.45`, no `pin-project-lite 0.2.17`, no yanked `serde* 1.0.229`, and no vulnerable `serde_json 1.0.154`.
- [ ] `src/build_info/mod.rs` adapts `BuildInfoError::{OpenRepository, FindReference, ShortenRevision}` to `gix::Error` with preserved variant names and display prefixes, adds `BuildInfoError::SystemTimeOutOfRange`, and implements `unix_timestamp_secs` with checked arithmetic and pre-epoch floor semantics.
- [ ] Regression tests cover `unix_timestamp_secs` (epoch, post-epoch, pre-epoch exact, pre-epoch fractional) and `build-info` in disposable temporary Git repos (valid committed `HEAD` writes exact 2-field `{revision, build_time}` JSON; non-repo directory reports `Failed to open repository`; unborn `HEAD` reports `Head ID not found` or `Failed to find reference`; missing parent directory reports `Failed to write to output file`).
- [ ] Zero lint suppressions added, zero audit ignores added, and zero unrelated files changed.

**Verification:**
- [ ] `cargo fmt --check`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`
- [ ] `cargo build --locked --verbose`
- [ ] `cargo test --locked --verbose`
- [ ] `cargo audit --deny warnings` (note if `cargo-audit` is not installed locally and report exact CI verification expectation; do not weaken lockfile or workflow)
- [ ] `git diff --check`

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

**Acceptance criteria:**
- [ ] `docs/cli.md` no longer references `chrono::Utc::now().timestamp()` and accurately describes UTC Unix epoch seconds from `std::time::SystemTime`.
- [ ] `CONTRIBUTING.md` no longer lists `chrono` under `src/build_info/mod.rs` and notes Rust `>= 1.95` (from `gix 0.91.0`).
- [ ] No unrelated edits to other documentation files.

**Verification:**
- [ ] `git diff --check`
- [ ] `grep -n "chrono" docs/cli.md CONTRIBUTING.md` returns no stale matches.

**Dependencies:** `T001`

**Files likely touched:**
- `docs/cli.md`
- `CONTRIBUTING.md`

**Estimated scope:** Small (2 files)

---

## Checkpoint: Complete

- [ ] `T002` and `T003` individually reviewed (`code-review-and-quality` + `doubt-driven-development`), approved at exact SHAs, merged sequentially into `dependabot/cargo/gix-0.90.0`, and coder branches cleaned up.
- [ ] Final verification on the merged overall branch tip confirms formatting, strict Clippy, build, tests, `cargo audit --deny warnings`, and `git diff --check` pass, and PR #30 CI checks are triggered/tracked.
- [ ] Parent issue `QQ-39` moved to `in_review`.
