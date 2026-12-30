//! A stand-in of `gh` for the tests of `nuc sense repo-settings`, a program on every platform that
//! a test copies first on the `PATH` as `gh` (SEC-checks-and-gh-spawned-directly §12). It answers
//! as the stand-in of the template's self-test does: `repo view` prints the file `repo` of the
//! directory `NUC_GH_STAND_IN` names, and `api <path>` or `api --paginate <path>` the file of that
//! path, each `/` a `_`, and exits 1 where there is none, as `gh` does on an error. It appends each
//! call to the file `calls` there: its working directory, `GIT_DIR=` and that variable or `-`, and
//! its arguments, each ended by a NUL byte, the call by the record separator 0x1e, since an
//! expression for `--jq` holds line breaks. It writes a line on the standard error, which `nuc`
//! must not pass on.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(dir) = env::var_os("NUC_GH_STAND_IN").map(PathBuf::from) else {
        return ExitCode::from(1);
    };
    let args: Vec<String> = env::args().skip(1).collect();
    let cwd = env::current_dir().map_or_else(|_| String::new(), |d| d.display().to_string());
    let git_dir = env::var("GIT_DIR").unwrap_or_else(|_| "-".to_owned());
    let mut record = Vec::new();
    for field in [cwd, format!("GIT_DIR={git_dir}")].iter().chain(&args) {
        record.extend_from_slice(field.as_bytes());
        record.push(0);
    }
    record.push(0x1e);
    let logged = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("calls"))
        .and_then(|mut file| file.write_all(&record));
    if logged.is_err() {
        return ExitCode::from(3);
    }
    // The token of the environment on the standard error, which `nuc` must not pass on.
    let token = env::var("GH_TOKEN").unwrap_or_default();
    eprintln!("stand-in: a line on the standard error, GH_TOKEN={token}");
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let file = match words.as_slice() {
        ["repo", "view", ..] => "repo".to_owned(),
        ["api", "--paginate", path, ..] | ["api", path, ..] => path.replace('/', "_"),
        _ => return ExitCode::from(1),
    };
    match fs::read(dir.join(file)) {
        Ok(bytes) if std::io::stdout().write_all(&bytes).is_ok() => ExitCode::SUCCESS,
        _ => ExitCode::from(1),
    }
}
