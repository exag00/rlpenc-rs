use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

use rlpenc::encode_line;

const USAGE: &str = r#"rlpenc - encode nested byte arrays with RLP

Usage:
  rlpenc [TOKENS...]
  rlpenc --input FILE

Arguments:
  TOKENS  Comma-separated hex byte strings; brackets nest lists.

Options:
  -i, --input FILE  Read one expression per line from FILE, or - for stdin.
  -h, --help        Print this help.
  -V, --version     Print version.
"#;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut input_path: Option<String> = None;
    let mut tokens: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("rlpenc {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-i" | "--input" => {
                let path = args
                    .next()
                    .ok_or_else(|| "--input needs a path".to_string())?;
                input_path = Some(path);
            }
            "-" => input_path = Some("-".to_string()),
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ => tokens.push(arg),
        }
    }

    if !tokens.is_empty() {
        let expression = tokens.join(",");
        let encoded =
            encode_line(&expression).map_err(|err| format!("{expression}: {err}"))?;
        println!("{encoded}");
        return Ok(());
    }

    let mut reader: Box<dyn BufRead> = match input_path.as_deref() {
        Some("-") | None => Box::new(BufReader::new(io::stdin())),
        Some(path) => Box::new(BufReader::new(
            File::open(path).map_err(|err| format!("{path}: {err}"))?,
        )),
    };

    let mut processed = false;
    for line in reader.lines() {
        let line = line.map_err(|err| err.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let encoded = encode_line(trimmed).map_err(|err| format!("{trimmed}: {err}"))?;
        println!("{encoded}");
        processed = true;
    }

    if !processed {
        return Err("no input".to_string());
    }
    Ok(())
}
