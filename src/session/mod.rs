pub(crate) mod batch;
pub(crate) mod broker;
pub(crate) mod client;
mod config;
mod context;
pub(crate) mod custody;
pub(crate) mod host;
mod platform;
pub(crate) mod report;
mod trace;
mod wakeup;
mod wire;

use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Mode {
    Fast,
    Cold,
}

#[derive(Clone, Debug, clap::Args)]
pub struct Options {
    /// Prepared application binding manifest.
    #[arg(long)]
    pub binding: PathBuf,
    /// fast allows reuse, cold starts fresh.
    #[arg(long, value_enum, default_value = "fast", hide_possible_values = true)]
    pub mode: Mode,
    /// Write a JSON session report.
    #[arg(long)]
    pub report: Option<PathBuf>,
    /// Stream call timings to a new JSON Lines file.
    #[arg(long, value_name = "FILE")]
    pub trace: Option<PathBuf>,
    /// Reject forwarded calls that need a fresh process.
    #[arg(long)]
    pub require_warm: bool,
}
