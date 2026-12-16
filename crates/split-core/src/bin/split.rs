//! `split`: the training log for agents and scripts. Same API as the phone.
//!
//! Every command prints JSON on stdout. Errors print `{"error": code,
//! "message": text}` and exit 1. See the README's "Agent access" section.

use std::path::PathBuf;

use split_core::{ApiError, Request, store};

const USAGE: &str = "usage: split [--file PATH] <command>

commands (all print JSON):
  today                          today's plan and the next set, prefilled
  log-set [--load LB] [--reps N] log the next set (defaults: the prefill)
  undo                           take back the open session's last set
  finish                         finish the open session
  pick-day N                     choose today's day (1-6) before the first set
  history [--limit N]            sessions (newest first), PRs, totals
  export                         the whole log
  import FILE|-                  replace the log with FILE (validated; old one kept as .bak)
  schema                         the save file's JSON Schema

file: --file, else $GVS_DATA_DIR/split.json, else ~/.gta-vi-split/split.json";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let file = take(&mut args, "--file").map(PathBuf::from).unwrap_or_else(default_path);
    match run(&file, args) {
        Ok(out) => println!("{out}"),
        Err(e) => {
            println!("{}", serde_json::json!({ "error": e.0, "message": e.1 }));
            std::process::exit(1);
        }
    }
}

struct Fail(String, String);

impl From<ApiError> for Fail {
    fn from(e: ApiError) -> Self {
        Fail(serde_json::to_value(e).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default(), e.to_string())
    }
}

fn fail(code: &str, message: impl Into<String>) -> Fail {
    Fail(code.into(), message.into())
}

fn default_path() -> PathBuf {
    match std::env::var_os("GVS_DATA_DIR") {
        Some(dir) => PathBuf::from(dir).join(store::FILE),
        None => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".gta-vi-split").join(store::FILE),
    }
}

/// Remove `--flag VALUE` from `args` and return VALUE.
fn take(args: &mut Vec<String>, flag: &str) -> Option<String> {
    let i = args.iter().position(|a| a == flag)?;
    args.remove(i);
    Some(if i < args.len() { args.remove(i) } else { String::new() })
}

fn num<T: std::str::FromStr>(args: &mut Vec<String>, flag: &str) -> Result<Option<T>, Fail> {
    take(args, flag).map(|v| v.parse().map_err(|_| fail("bad_argument", format!("{flag} wants a number, got '{v}'")))).transpose()
}

/// Command-line words to a `Request`.
fn request(mut args: Vec<String>) -> Result<Request, Fail> {
    let cmd = if args.is_empty() { String::new() } else { args.remove(0) };
    Ok(match cmd.as_str() {
        "today" => Request::Today,
        "log-set" => Request::LogSet { load: num(&mut args, "--load")?, reps: num(&mut args, "--reps")? },
        "undo" => Request::Undo,
        "finish" => Request::Finish,
        "pick-day" => Request::PickDay { day: args.first().and_then(|d| d.parse().ok()).ok_or_else(|| fail("bad_argument", "pick-day wants a day number, 1-6"))? },
        "history" => Request::History { limit: num(&mut args, "--limit")? },
        "export" => Request::Export,
        "schema" => Request::Schema,
        "import" => {
            let src = args.first().ok_or_else(|| fail("bad_argument", "import wants a file, or - for stdin"))?;
            let text = if src == "-" { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(src) };
            Request::Import { json: text.map_err(|e| fail("bad_argument", e.to_string()))? }
        }
        _ => return Err(fail("usage", USAGE)),
    })
    .and_then(|req| {
        // A typo'd flag must not log a set with the defaults.
        let extra = match req {
            Request::PickDay { .. } | Request::Import { .. } => args.len() > 1,
            _ => !args.is_empty(),
        };
        if extra { Err(fail("bad_argument", format!("unexpected arguments: {}", args.join(" ")))) } else { Ok(req) }
    })
}

fn run(file: &PathBuf, args: Vec<String>) -> Result<String, Fail> {
    let req = request(args)?;
    let mut log = store::load(file).map_err(|_| fail("unreadable", format!("{} is not a training log", file.display())))?.unwrap_or_default();
    let import = matches!(req, Request::Import { .. });
    let writes = req.writes();
    let out = log.handle(req, store::now())?;
    if import && file.exists() {
        std::fs::copy(file, file.with_extension("json.bak")).map_err(|e| fail("io", e.to_string()))?;
    }
    if writes {
        store::save(file, &log).map_err(|e| fail("io", e.to_string()))?;
    }
    serde_json::to_string_pretty(&out).map_err(|e| fail("internal", e.to_string()))
}
