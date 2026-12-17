use clap::{Parser, Subcommand};
use std::ffi::OsString;
use std::path::PathBuf;

mod help;

const MANAGED: &str = "Managed execution (requires --binding)";

/// Record commands and output in executable Markdown. Replay to catch changes.
///
/// Recording and replay need no SDK by default. For repeated Python, JVM or
/// Node.js calls, opt in to a warm session to share application startup.
/// Use session or verify with --binding and the project's SDK adapter.
/// No binding? Coding agents should ask the user before recording.
///   "Record normally, or add SDK support to keep the CLI warm?"
/// See mdrun guide sessions --section warm-execution
#[derive(Debug, Parser)]
#[command(version, verbatim_doc_comment, after_long_help = help::ROOT)]
pub struct Cli {
    /// Run code in DIR. Document paths use the original cwd.
    #[arg(long, global = true, value_name = "DIR")]
    pub workdir: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a new Markdown document.
    #[command(after_long_help = help::INIT)]
    Init {
        /// New file in an existing directory.
        file: PathBuf,
        /// Title for the new document.
        title: OsString,
    },

    /// Append a Markdown heading or explanation.
    #[command(after_long_help = help::NOTE)]
    Note {
        /// Existing document to update.
        file: PathBuf,
        /// Markdown text (default: stdin).
        text: Option<OsString>,
    },

    /// Run code and append it with its output.
    #[command(after_long_help = help::EXEC)]
    Exec {
        /// Existing document to update.
        file: PathBuf,
        /// Interpreter invoked as LANG -c CODE.
        lang: OsString,
        /// Code to run (default: stdin).
        code: Option<OsString>,
    },

    /// Copy and embed an image.
    #[command(after_long_help = help::IMAGE)]
    Image {
        /// Existing document to update.
        file: PathBuf,
        /// Image path or ![alt](path) (default: stdin).
        input: Option<OsString>,
    },

    /// Remove the last entry.
    #[command(after_long_help = help::POP)]
    Pop {
        /// Existing document to update.
        file: PathBuf,
    },

    /// Rerun commands and compare recorded output.
    #[command(after_long_help = help::VERIFY)]
    Verify {
        /// Document to replay.
        file: PathBuf,
        /// Write updated captures to FILE.
        #[arg(long, value_name = "FILE")]
        output: Option<PathBuf>,
        /// Use a prepared application binding.
        #[arg(help_heading = MANAGED, long, value_name = "FILE")]
        binding: Option<PathBuf>,
        /// Mode (default: fast).
        #[arg(help_heading = MANAGED, long, value_enum, requires = "binding")]
        mode: Option<crate::session::Mode>,
        /// Write a JSON session report.
        #[arg(help_heading = MANAGED, long, requires = "binding", value_name = "FILE")]
        report: Option<PathBuf>,
        /// Stream call timings to a new JSON Lines file.
        #[arg(help_heading = MANAGED, long, requires = "binding", value_name = "FILE")]
        trace: Option<PathBuf>,
        /// Reject forwarded calls that need a fresh process.
        #[arg(help_heading = MANAGED, long, requires = "binding")]
        require_warm: bool,
    },

    /// Verify independent documents in parallel with a binding.
    #[command(after_long_help = help::VERIFY_MANY)]
    VerifyMany {
        #[command(flatten)]
        options: crate::session::batch::Options,
        /// Documents to verify, in input order.
        #[arg(required = true, num_args = 1.., value_name = "FILE")]
        files: Vec<PathBuf>,
    },

    /// Print a script to recreate a document.
    #[command(after_long_help = help::EXTRACT)]
    Extract {
        /// Document to extract.
        file: PathBuf,
        /// Document path in the generated script.
        #[arg(long, value_name = "NAME")]
        filename: Option<OsString>,
    },

    /// Refresh Markdown excerpts without running commands.
    #[command(after_long_help = help::SYNC)]
    Sync {
        /// Pages containing local include comments.
        #[arg(required = true, num_args = 1.., value_name = "FILE")]
        files: Vec<PathBuf>,
        /// Exit 1 if stale. Show differences unless listing. Write nothing.
        #[arg(long)]
        check: bool,
        /// List active includes and their freshness without writing.
        #[arg(long)]
        list: bool,
        /// Require exactly one matching include per page. Requires --check. Repeat for more.
        #[arg(long, requires = "check", value_name = "SPEC")]
        require_include: Vec<String>,
    },

    /// Find commands without running them.
    #[command(after_long_help = help::LIST)]
    List {
        /// Documents to inspect, in inventory order.
        #[arg(required = true, num_args = 1.., value_name = "FILE")]
        files: Vec<PathBuf>,
        /// Match text in filenames, headings or full commands.
        #[arg(long, value_name = "TEXT")]
        filter: Option<String>,
        /// Show the matching line or preview (needs --filter).
        #[arg(long, requires = "filter")]
        match_excerpt: bool,
        /// Print a JSON array.
        #[arg(long)]
        json: bool,
    },

    /// Show a command by block number without running it.
    #[command(after_long_help = help::PREVIEW)]
    Preview {
        /// Document to inspect.
        file: PathBuf,
        /// Block number from list.
        block: usize,
    },

    /// Optional warm calls for Python, JVM or Node.js (SDK adapter).
    #[command(after_long_help = help::SESSION)]
    Session {
        #[command(flatten)]
        options: crate::session::Options,
        /// Command and arguments to run in the session.
        #[arg(last = true, required = true)]
        command: Vec<OsString>,
    },

    /// Read offline guides, e.g. mdrun guide sessions.
    #[command(after_long_help = help::GUIDE)]
    Guide {
        /// Omit to list topics.
        #[arg(value_enum)]
        topic: Option<crate::guides::Topic>,
        /// List section IDs and headings.
        #[arg(long, requires = "topic", conflicts_with = "section")]
        sections: bool,
        /// Print a single section of this topic.
        #[arg(long, requires = "topic", value_name = "ID")]
        section: Option<String>,
    },

    #[command(name = "__custodian", hide = true)]
    Custodian {
        #[arg(long)]
        config: PathBuf,
    },

    #[command(name = "__anchor", hide = true)]
    Anchor,

    #[command(name = "__batch-publish", hide = true)]
    BatchPublish {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        diagnostics_only: bool,
    },
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStringExt;
    use std::path::Path;

    #[test]
    fn session_terminator_preserves_application_flags_and_native_arguments() {
        let application_args = [
            OsString::from("tool"),
            OsString::from("--help"),
            OsString::from("--binding=application.json"),
            OsString::from("--mode"),
            OsString::from("application-mode"),
            OsString::from_vec(b"native-\xff".to_vec()),
        ];
        let cli = Cli::try_parse_from(
            ["mdrun", "session", "--binding", "binding.json", "--"]
                .map(OsString::from)
                .into_iter()
                .chain(application_args.iter().cloned()),
        )
        .unwrap();
        let Command::Session { options, command } = cli.command else {
            panic!("expected session command");
        };
        assert_eq!(options.binding, PathBuf::from("binding.json"));
        assert_eq!(command, application_args);
    }

    #[test]
    fn native_paths_interpreters_and_code_keep_their_original_bytes() {
        let file = OsString::from_vec(b"doc-\xff.md".to_vec());
        let lang = OsString::from_vec(b"interpreter-\xfe".to_vec());
        let code = OsString::from_vec(b"code \xfd".to_vec());
        let workdir = OsString::from_vec(b"work-\xfc".to_vec());
        let cli = Cli::try_parse_from([
            OsString::from("mdrun"),
            OsString::from("exec"),
            file.clone(),
            lang.clone(),
            code.clone(),
            OsString::from("--workdir"),
            workdir.clone(),
        ])
        .unwrap();
        assert_eq!(cli.workdir.unwrap(), PathBuf::from(workdir));
        let Command::Exec {
            file: actual_file,
            lang: actual_lang,
            code: actual_code,
            ..
        } = cli.command
        else {
            panic!("expected exec command");
        };
        assert_eq!(actual_file.as_path(), Path::new(&file));
        assert_eq!(actual_lang, lang);
        assert_eq!(actual_code, Some(code));
    }

    #[test]
    fn native_output_and_extraction_paths_keep_their_original_bytes() {
        let destination = OsString::from_vec(b"destination-\xff.md".to_vec());
        let verify = Cli::try_parse_from([
            OsString::from("mdrun"),
            OsString::from("verify"),
            OsString::from("--output"),
            destination.clone(),
            OsString::from("doc.md"),
        ])
        .unwrap();
        assert!(
            matches!(verify.command, Command::Verify { output: Some(output), .. } if output.as_path() == Path::new(&destination))
        );
        let extract = Cli::try_parse_from([
            OsString::from("mdrun"),
            OsString::from("extract"),
            OsString::from("doc.md"),
            OsString::from("--filename"),
            destination.clone(),
        ])
        .unwrap();
        assert!(
            matches!(extract.command, Command::Extract { filename: Some(filename), .. } if filename == destination)
        );
    }
}
