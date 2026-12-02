//! SigmaOS-wallpaper — SigmaOS wallpaper registry CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_wallpaper::SigmaOSWallpaper`.
//! State persists via `save_to`/`load_from` at `$XDG_STATE_HOME/sigmaos/wallpaper.json`.

use sigmaos_wallpaper::{SigmaOSWallpaper, Wallpaper};
use std::env;
use std::path::PathBuf;
use std::process::exit;

fn state_file() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/wallpaper.json")
}

fn load() -> SigmaOSWallpaper {
    let path = state_file();
    if path.exists() {
        if let Ok(w) = SigmaOSWallpaper::load_from(&path) {
            return w;
        }
    }
    SigmaOSWallpaper::new()
}

fn save(w: &SigmaOSWallpaper) -> Result<(), String> {
    w.save_to(&state_file())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-wallpaper <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <id> <name> <path>");
    eprintln!("  list");
    eprintln!("  get <id>");
    eprintln!("  output <name>               register an output");
    eprintln!("  set [output] <id>           set wallpaper (no output = random)");
    eprintln!("  current <output>");
    eprintln!("  cycle <output>");
    eprintln!("  random <output>");
    eprintln!("  hint <output>               theme hint for current wallpaper");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut wp = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-wallpaper add <id> <name> <path>".into());
                }
                wp.register(Wallpaper::new(&args[1], &args[2], &args[3]))
                    .map_err(|e| e.to_string())?;
                save(&wp)?;
                println!("added wallpaper '{}'", args[1]);
            }
            "list" => {
                for w in wp.wallpapers() {
                    println!("{} — {} ({})", w.id, w.name, w.path);
                }
                println!("count: {}", wp.count());
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wallpaper get <id>".into());
                }
                match wp.get(&args[1]) {
                    Some(w) => println!(
                        "id: {}\nname: {}\npath: {}\nvariant: {}",
                        w.id,
                        w.name,
                        w.path,
                        w.suggested_variant()
                    ),
                    None => return Err(format!("wallpaper '{}' not found", args[1])),
                }
            }
            "output" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wallpaper output <name>".into());
                }
                wp.add_output(&args[1]);
                save(&wp)?;
                println!("registered output '{}'", args[1]);
            }
            "set" => {
                // set [output] <id>  — if 2 args, treat first as id with random output
                let (output, id) = if args.len() == 3 {
                    (Some(args[1].as_str()), args[2].as_str())
                } else if args.len() == 2 {
                    (None, args[1].as_str())
                } else {
                    return Err("usage: sigmaos-wallpaper set [output] <id>".into());
                };
                wp.set(output, id).map_err(|e| e.to_string())?;
                save(&wp)?;
                println!("set -> {}", id);
            }
            "current" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wallpaper current <output>".into());
                }
                match wp.current(&args[1]) {
                    Some(w) => println!("{}", w.id),
                    None => println!("(none)"),
                }
            }
            "cycle" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wallpaper cycle <output>".into());
                }
                let pick = wp.cycle(&args[1]).map_err(|e| e.to_string())?;
                save(&wp)?;
                println!("cycled -> {}", pick);
            }
            "random" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wallpaper random <output>".into());
                }
                let pick = wp.random(&args[1]).map_err(|e| e.to_string())?;
                save(&wp)?;
                println!("random -> {}", pick);
            }
            "hint" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wallpaper hint <output>".into());
                }
                match wp.theme_hint(&args[1]) {
                    Some(h) => println!("{h}"),
                    None => println!("(none)"),
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-wallpaper: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
