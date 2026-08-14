//! fmode: report and normalize file permission bits.

mod mode;
mod report;
mod symbolic;

use std::process::ExitCode;

const USAGE: &str = "\
fmode - report and normalize file permission bits

usage:
  fmode <mode> [--base OCTAL] [--check] [--json]

  <mode>   octal such as 0755, or symbolic such as u=rwx,go=rx
  --base   starting mode for symbolic expressions, default 0000
  --check  exit 1 when the result carries risky bits
  --json   emit one JSON object instead of the text report

exit codes: 0 clean, 1 warnings, 2 bad input";

struct Options {
    spec: String,
    base: u32,
    check: bool,
    json: bool,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut spec: Option<String> = None;
    let mut base = 0u32;
    let mut check = false;
    let mut json = false;
    let mut index = 0usize;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--check" {
            check = true;
        } else if arg == "--json" {
            json = true;
        } else if arg == "--help" || arg == "-h" {
            return Err(String::from("help"));
        } else if arg == "--base" {
            index += 1;
            let raw = args
                .get(index)
                .ok_or_else(|| String::from("--base needs a value"))?;
            base = mode::parse_octal(raw).map_err(|err| err.to_string())?;
        } else if let Some(raw) = arg.strip_prefix("--base=") {
            base = mode::parse_octal(raw).map_err(|err| err.to_string())?;
        } else if arg.starts_with('-') && arg.len() > 1 {
            return Err(format!("unknown option: {}", arg));
        } else if spec.replace(arg.to_string()).is_some() {
            return Err(String::from("only one mode specification is accepted"));
        }
        index += 1;
    }
    let spec = spec.ok_or_else(|| String::from("missing mode specification"))?;
    Ok(Options {
        spec,
        base,
        check,
        json,
    })
}

fn resolve(options: &Options) -> Result<u32, mode::ModeError> {
    if options.spec.bytes().all(|byte| byte.is_ascii_digit()) {
        mode::parse_octal(&options.spec)
    } else {
        symbolic::apply(options.base, &options.spec)
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = match parse_args(&args) {
        Ok(options) => options,
        Err(message) if message == "help" => {
            println!("{}", USAGE);
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("fmode: {}", message);
            eprintln!("{}", USAGE);
            return ExitCode::from(2);
        }
    };
    let resolved = match resolve(&options) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("fmode: {}", err);
            return ExitCode::from(2);
        }
    };
    let report = report::Report {
        spec: &options.spec,
        base: options.base,
        mode: resolved,
    };
    if options.json {
        println!("{}", report.json());
    } else {
        print!("{}", report.text());
    }
    if options.check && !mode::warnings(resolved).is_empty() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
