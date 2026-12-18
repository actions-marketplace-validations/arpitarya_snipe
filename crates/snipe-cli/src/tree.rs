//! `snipe tree`: the syntax tree the engine sees (SR-RULE-AUTHORING
//! decision 3), named nodes with their fields and positions.

use crate::{fail, usage};
use clap::Args;
use snipe_core::Language;
use snipe_report::Format;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Args)]
pub struct TreeArgs {
    /// The file to show.
    file: Option<PathBuf>,
    /// The language of `-e` code (or to override the file's).
    #[arg(long)]
    lang: Option<String>,
    /// Code to parse instead of a file.
    #[arg(short = 'e', long = "expr")]
    expr: Option<String>,
    /// Only the nodes on this line.
    #[arg(long)]
    line: Option<u32>,
    /// text or json.
    #[arg(long, default_value = "text")]
    format: String,
}

pub fn tree(args: TreeArgs) -> ExitCode {
    let lang = match args.lang.as_deref().map(|l| Language::from_name(l).or_else(|| Language::from_fence_tag(l))) {
        Some(None) => {
            return fail(usage(
                format!("unknown language `{}`", args.lang.unwrap_or_default()),
                "the tree is parsed with a grammar, and snipe has none for this name",
                "the tree is printed for a language snipe supports",
            ));
        }
        Some(Some(l)) => Some(l),
        None => None,
    };
    let (text, language) = match (&args.expr, &args.file) {
        (Some(code), _) => match lang {
            Some(l) => (code.clone(), l),
            None => {
                return fail(usage(
                    "`-e` needs `--lang`",
                    "code given on the command line has no file name to tell snipe its language",
                    "the tree is printed for the language you name",
                ));
            }
        },
        (None, Some(file)) => {
            let Some(language) = lang.or_else(|| Language::from_path(file)) else {
                return fail(usage(
                    "unknown file type; pass --lang",
                    "snipe picks a language from a file's extension, and this one is not among the nine it supports",
                    "the tree is printed for the language you name",
                ));
            };
            match std::fs::read_to_string(file) {
                Ok(t) => (t, language),
                Err(e) => {
                    return fail(usage(
                        format!("{}: {e}", file.display()),
                        "the file could not be read, so there is no code to print a tree of",
                        "the tree is printed from the file's code",
                    ));
                }
            }
        }
        (None, None) => {
            return fail(usage(
                "give a file, or `--lang <l> -e \"<code>\"`",
                "the tree is printed for some code, and nothing says which",
                "the tree is printed for the file or the code you give",
            ));
        }
    };
    match crate::format(&args.format) {
        Ok(Format::Json) => println!("{}", serde_json::to_string_pretty(&snipe_report::tree_json(language, &text, args.line)).expect("json")),
        Ok(_) => print!("{}", snipe_report::tree_text(language, &text, args.line)),
        Err(e) => return fail(e),
    }
    ExitCode::SUCCESS
}
