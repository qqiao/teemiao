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

//! Build information related functionalities.

use clap::Args;
use log::{debug, info, trace};
use rust_i18n::t;
use serde::Serialize;
use std::path::{PathBuf, absolute};
use thiserror::Error;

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

    /// The HEAD reference does not point to a valid commit ID.
    #[error("Head ID not found")]
    HeadIdNotFound,

    /// An error occurred while writing to the output file.
    #[error("Failed to write to output file: {0}")]
    WriteOutput(#[from] std::io::Error),

    /// An error occurred while serializing the build info.
    #[error("Failed to serialize build info: {0}")]
    Serialize(#[from] serde_json::Error),
}

/// Generates structured build metadata in JSON format.
///
/// Writes a pretty-printed JSON file containing the current Git repository's
/// shortened `HEAD` revision (`revision`) and the UTC Unix timestamp in seconds
/// (`build_time`). Requires the current working directory to be a Git
/// repository with a valid `HEAD` commit and the output file's parent directory
/// to exist.
#[derive(Debug, Args)]
#[command()]
pub struct BuildInfoCommand {
    /// Path to the output file where build information will be written.
    ///
    /// If not specified, defaults to `./build_info.json` in the current
    /// working directory.
    #[arg(
        default_value = "./build_info.json",
        value_name = "FILE",
        help = t!("build_info.out.help"),
        long_help = t!("build_info.out.long_help"),
    )]
    out: Option<PathBuf>,
}

/// Build information data structure.
///
/// Contains metadata about the build process including the git revision
/// and the timestamp when the build was created.
#[derive(Debug, Serialize)]
pub struct BuildInfo {
    /// The current git revision (short hash) of the code base.
    revision: String,

    /// The Unix timestamp (seconds since epoch) when the build was created.
    build_time: i64,
}

impl BuildInfoCommand {
    /// Executes the build information generation command.
    ///
    /// This method gathers build metadata from the current git repository
    /// and writes it to the specified output file in JSON format.
    ///
    /// # Errors
    ///
    /// Returns a `BuildInfoError` if:
    /// - The current directory cannot be determined or accessed
    /// - The git repository cannot be opened
    /// - The HEAD reference cannot be retrieved
    /// - The output file cannot be created or written to
    /// - JSON serialization fails
    pub fn run(&self) -> Result<(), BuildInfoError> {
        info!("{}", t!("log.generating_build_info"));

        trace!("{}", t!("log.getting_cwd"));
        let cwd = std::env::current_dir()?;
        let cwd = absolute(cwd)?.canonicalize()?;
        trace!("{}", t!("log.cwd", path = cwd.display()));

        trace!("{}", t!("log.determining_output"));
        // if out is not set, default to ${cwd}/build_info.json
        let out = self.out.clone().unwrap_or_else(|| {
            let mut path = cwd.clone();
            path.push("build_info.json");
            path
        });
        let out = absolute(out)?;
        debug!("{}", t!("log.output_file", path = out.display()));

        trace!("{}", t!("log.opening_repo", path = cwd.display()));
        let repo = gix::open(&cwd).map_err(BuildInfoError::OpenRepository)?;
        trace!("{}", t!("log.repo_opened"));

        trace!("{}", t!("log.getting_head"));
        let head = repo.head().map_err(BuildInfoError::FindReference)?;
        trace!(
            "{}",
            t!("log.head_obtained", id = format!("{:?}", head.id()))
        );

        trace!(
            "{}",
            t!("log.getting_short_rev", id = format!("{:?}", head.id()))
        );
        let revision = head
            .id()
            .ok_or(BuildInfoError::HeadIdNotFound)?
            .shorten()
            .map_err(BuildInfoError::ShortenRevision)?
            .to_string();
        trace!("{}", t!("log.short_rev_obtained", revision = revision));

        let build_info = BuildInfo {
            revision,
            build_time: chrono::Utc::now().timestamp(),
        };
        trace!(
            "{}",
            t!("log.build_info_created", info = format!("{:?}", build_info))
        );

        trace!("{}", t!("log.writing_build_info", path = out.display()));
        // write to file
        let file = std::fs::File::create(out.clone())?;
        serde_json::to_writer_pretty(file, &build_info)?;
        info!("{}", t!("log.build_info_written", path = out.display()));

        Ok(())
    }
}
