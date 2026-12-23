// Copyright 2024 Qian Qiao
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Build metadata and error contracts exercised in isolated subprocesses.

use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_REPO: AtomicUsize = AtomicUsize::new(0);

struct Sandbox {
    root: PathBuf,
    repo: PathBuf,
}

fn is_git_environment_name(name: &OsStr) -> bool {
    name.to_string_lossy()
        .as_bytes()
        .get(..4)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"GIT_"))
}

impl Sandbox {
    fn new() -> Self {
        let root = loop {
            let path = std::env::temp_dir().join(format!(
                "teemiao-build-info-{}-{}",
                std::process::id(),
                NEXT_REPO.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => panic!("create test directory: {err}"),
            }
        };
        fs::write(root.join("gitconfig"), "").unwrap();
        let repo = root.join("repo");
        fs::create_dir(&repo).unwrap();
        Self { root, repo }
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        // Ignore inherited repository/config overrides without changing process state.
        for (name, _) in std::env::vars_os() {
            if is_git_environment_name(&name) {
                command.env_remove(name);
            }
        }
        command
            .current_dir(&self.repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.root.join("gitconfig"))
            .env("GIT_AUTHOR_NAME", "Build Info Test")
            .env("GIT_AUTHOR_EMAIL", "build-info@example.invalid")
            .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z")
            .env("GIT_COMMITTER_NAME", "Build Info Test")
            .env("GIT_COMMITTER_EMAIL", "build-info@example.invalid")
            .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z")
            .env("LC_ALL", "en_US.UTF-8");
        command
    }

    fn git(&self, args: &[&str]) -> String {
        let output = self.command("git").args(args).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn init(&self) {
        self.git(&["init", "--quiet", "--initial-branch=main"]);
        self.git(&["config", "core.abbrev", "7"]);
    }

    fn commit(&self) {
        self.init();
        fs::write(self.repo.join("fixture.txt"), "build info fixture\n").unwrap();
        self.git(&["add", "fixture.txt"]);
        self.git(&[
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--quiet",
            "-m",
            "fixture",
        ]);
    }

    fn build_info(&self, args: &[&str]) -> Output {
        self.command(env!("CARGO_BIN_EXE_teemiao"))
            .arg("build-info")
            .args(args)
            .output()
            .unwrap()
    }

    fn assert_error(&self, args: &[&str], prefixes: &[&str]) {
        let output = self.build_info(args);
        // Runtime errors historically print to stderr but exit successfully.
        assert!(output.status.success(), "{output:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            prefixes.iter().any(|prefix| stderr.contains(prefix)),
            "{stderr}"
        );
        assert!(!self.repo.join("build_info.json").exists());
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn committed_head_writes_exact_build_info_schema() {
    let sandbox = Sandbox::new();
    sandbox.commit();
    let before = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let output = sandbox.build_info(&[]);
    let after = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(sandbox.repo.join("build_info.json")).unwrap()).unwrap();
    let object = json.as_object().unwrap();
    assert_eq!(object.len(), 2);
    assert_eq!(
        object["revision"],
        sandbox.git(&["rev-parse", "--short", "HEAD"])
    );
    let timestamp = object["build_time"].as_i64().unwrap();
    assert!((i64::try_from(before).unwrap()..=i64::try_from(after).unwrap()).contains(&timestamp));
}

#[test]
fn non_repository_reports_open_repository_error() {
    Sandbox::new().assert_error(&[], &["Failed to open repository"]);
}

#[test]
fn unborn_head_reports_reference_error() {
    let sandbox = Sandbox::new();
    sandbox.init();
    sandbox.assert_error(&[], &["Head ID not found", "Failed to find reference"]);
}

#[test]
fn missing_output_parent_reports_write_error() {
    let sandbox = Sandbox::new();
    sandbox.commit();
    sandbox.assert_error(
        &["missing/build_info.json"],
        &["Failed to write to output file"],
    );
    assert!(!sandbox.repo.join("missing").exists());
}

#[test]
fn sandbox_cleanup_does_not_panic_when_removal_fails() {
    let sandbox = Sandbox::new();
    fs::remove_dir_all(&sandbox.root).unwrap();
    assert!(std::panic::catch_unwind(|| drop(sandbox)).is_ok());
}

#[test]
fn git_environment_names_are_matched_case_insensitively() {
    for name in [
        "GIT_DIR",
        "git_dir",
        "Git_Config_Global",
        "git_CONFIG_COUNT",
    ] {
        assert!(is_git_environment_name(OsStr::new(name)), "{name}");
    }
    for name in ["", "GIT", "GITHUB_TOKEN", "PATH", "🦀GIT_DIR"] {
        assert!(!is_git_environment_name(OsStr::new(name)), "{name}");
    }
}
