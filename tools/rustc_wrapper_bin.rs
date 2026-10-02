//! Enveloppe rustc pour produire vitral.scr a cote de vitral.exe.
//!
//! Cargo appelle ce programme a la place de rustc. Il relance le vrai
//! compilateur avec les memes arguments, puis recopie le binaire quand
//! il s'agit de vitral. Windows lance l'ecran de veille par l'extension .scr.

use std::path::Path;
use std::process::Command;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        std::process::exit(1);
    }
    let program = args.remove(0);
    if program.to_ascii_lowercase().contains("clippy-driver") {
        let drop_rustc = args.first().is_some_and(|arg| {
            let lower = arg.to_ascii_lowercase();
            lower.ends_with("rustc.exe") || lower == "rustc"
        });
        if drop_rustc {
            args.remove(0);
        }
    }

    let status = Command::new(&program).args(&args).status();
    let code = match status {
        Ok(status) => status.code().unwrap_or(1),
        Err(err) => {
            eprintln!("rustc wrapper: {err}");
            1
        }
    };
    if code != 0 {
        std::process::exit(code);
    }
    copy_scr(&args);
}

fn copy_scr(args: &[String]) {
    let mut crate_name = None;
    let mut crate_type = None;
    let mut out_dir = None;
    let mut index = 0;
    while index < args.len() {
        let next = args.get(index + 1).map(String::as_str);
        match args[index].as_str() {
            "--crate-name" => crate_name = next,
            "--crate-type" => crate_type = next,
            "--out-dir" => out_dir = next,
            _ => {}
        }
        index += 1;
    }
    if crate_name != Some("vitral") || crate_type != Some("bin") {
        return;
    }
    let Some(dir) = out_dir else {
        return;
    };
    let dir = Path::new(dir);
    if dir.file_name().and_then(|name| name.to_str()) != Some("deps") {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut newest: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !(name.starts_with("vitral") && name.ends_with(".exe")) {
            continue;
        }
        let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) else {
            continue;
        };
        if newest.as_ref().is_none_or(|(time, _)| modified >= *time) {
            newest = Some((modified, path));
        }
    }
    if let Some((_, exe)) = newest {
        if let Some(parent) = dir.parent() {
            let _ = std::fs::copy(exe, parent.join("vitral.scr"));
        }
    }
}
