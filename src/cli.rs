use std::path::PathBuf;

use clap::{Args, Parser};

#[derive(Debug, Parser)]
#[command(version, propagate_version = true)]
pub enum Cli {
    /// Exports single Mercurial repository to Git fast-import compatible format
    #[command(name = "single")]
    Single {
        /// The Mercurial repo for import to git
        #[arg(value_parser = clap::value_parser!(PathBuf), value_name = "hg-repo")]
        hg_repo: PathBuf,
        /// The Git repo to import to. Creates repo if it does not exist. Otherwise saved state must exist.
        #[arg(value_parser = clap::value_parser!(PathBuf), value_name = "git-repo")]
        git_repo: Option<PathBuf>,
        /// Repository configuration in toml format.
        #[arg(value_parser = clap::value_parser!(PathBuf), long, short)]
        config: Option<PathBuf>,
        /// Limit high revision to import.
        #[arg(long = "limit-high")]
        limit_high: Option<usize>,
        /// Default branch to use.
        #[arg(long = "default-branch")]
        default_branch: Option<String>,
        #[command(flatten)]
        common: Common,
    },
    /// Exports multiple Mercurial repositories to single Git repo in fast-import compatible format
    #[command(name = "multi")]
    Multi {
        /// Repositories configuration in toml format.
        #[arg(value_parser = clap::value_parser!(PathBuf), long, short)]
        config: PathBuf,
        #[command(flatten)]
        common: Common,
    },
    /// Rebuilds saved state of repo
    #[command(name = "build-marks")]
    BuildMarks {
        #[command(flatten)]
        args: BuildMarksArgs,
    },
    /// Generates completion scripts for your shell
    #[command(name = "completions", hide = true)]
    Completions {
        /// The shell to generate the script for
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

#[derive(Debug, Args)]
pub struct BuildMarksArgs {
    /// Authors remapping in toml format.
    #[arg(value_parser = clap::value_parser!(PathBuf), long, short)]
    pub authors: Option<PathBuf>,
    /// The Mercurial repo which was imported to git.
    #[arg(value_parser = clap::value_parser!(PathBuf), value_name = "hg-repo")]
    pub hg_repo: PathBuf,
    /// The Git repo to save state to. Existing saved state would be updated with actual state.
    #[arg(value_parser = clap::value_parser!(PathBuf), value_name = "git-repo")]
    pub git_repo: PathBuf,
    /// Offset for git fast-import marks in Git repository. Optional, default is 0.
    #[arg(long, short)]
    pub offset: Option<usize>,
    /// Do not backup old marks.
    #[arg(long)]
    pub no_backup: bool,
}

#[derive(Debug, Args)]
pub struct Common {
    /// Authors remapping in toml format.
    #[arg(value_parser = clap::value_parser!(PathBuf), long, short)]
    pub authors: Option<PathBuf>,
    /// Do not clean closed Mercurial branches.
    #[arg(long)]
    pub no_clean_closed_branches: bool,
    /// Compares resulting Git repo with Mercurial.
    #[arg(long)]
    pub verify: bool,
    /// Git maximum number of branches to maintain active at once.
    #[arg(long)]
    pub git_active_branches: Option<usize>,
    /// Log file. If present - additional log info would be printed to this file.
    #[arg(value_parser = clap::value_parser!(PathBuf), long)]
    pub log: Option<PathBuf>,
    /// Recreate Git repo before import if it exists.
    #[arg(long)]
    pub clean: bool,
    /// Produce minimal output only if new revisions loaded or error happened.
    #[arg(long)]
    pub cron: bool,
    /// Push target Git repository after successful import.
    #[arg(long)]
    pub target_push: bool,
    /// Pull target Git repository before push.
    #[arg(long)]
    pub target_pull: bool,
    /// Pull source Mercurial repository before import.
    #[arg(long)]
    pub source_pull: bool,
    /// Fix wrong Mercurial branch names (not compatible with git ref format).
    #[arg(long = "fix-wrong-branch-names")]
    pub fix_wrong_branchname: bool,
    /// Ignore unknown requirements.
    #[arg(long, short)]
    pub ignore_unknown_requirements: bool,
}
