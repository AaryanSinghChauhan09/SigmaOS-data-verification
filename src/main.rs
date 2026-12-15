//! sigmaos-data-verification — CLI over the DataVerification entity store.
//!
//! Commands per entity (check (VerificationCheck)):
//!   <entity> add <id> [field ...] | list | get <id> | count
//!   stats
//!
//! Store: `--store PATH`, `$SIGMAOS_DATA_VERIFICATION_STORE`, else
//! `$XDG_STATE_HOME/sigmaos/data-verification.db`.

use sigmaos_data_verification::{DataVerification, VerificationCheck};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-data-verification: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-data-verification [--store PATH] <command>\n\
         \n\
         commands:\n         \x20 check add <id> [fields...] | list | get <id> | count\n\
\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn store_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_DATA_VERIFICATION_STORE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/data-verification.db"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/data-verification.db"))
        })
        .unwrap_or_else(|| PathBuf::from("data-verification.db"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--store requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn arg_at(args: &[String], i: usize) -> &str {
    args.get(i).map(String::as_str).unwrap_or("")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match store_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut mgr = match DataVerification::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    let mut dirty = false;
    match cmd {
        "check" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                if let Err(err) = mgr.add_check(VerificationCheck {
                    id: arg_at(rest, 1).to_string(),
                    name: arg_at(rest, 2).to_string(),
                    data: arg_at(rest, 3).to_string(),
                    hash: arg_at(rest, 4).to_string(),
                }) {
                    return fail(err);
                }
                dirty = true;
            }
            Some("list") => {
                for item in mgr.check_items() {
                    println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.name.as_str(),
                            item.data.as_str(),
                            item.hash.as_str()
                        ]
                        .join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_check(id) {
                    Some(item) => println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.name.as_str(),
                            item.data.as_str(),
                            item.hash.as_str()
                        ]
                        .join("\t")
                    ),
                    None => return fail(format!("no check {id:?}")),
                }
            }
            Some("count") => println!("{}", mgr.check_items().count()),
            _ => usage(),
        },
        "stats" => {
            println!("check: {}", mgr.check_items().count());
        }
        _ => usage(),
    }

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    ExitCode::SUCCESS
}
