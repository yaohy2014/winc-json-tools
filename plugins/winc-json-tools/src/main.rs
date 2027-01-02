//! Command-line entry point used by the Winc plugin commands.
//!
//! Usage:
//!   winc-json-tools <beautify|uglify|escape|unescape|validate> [indent]
//!
//! The text to transform arrives on standard input as UTF-8.

use std::io::{self, Read, Write};
use std::process::ExitCode;

use winc_json_tools::{beautify, escape, indent_for_setting, uglify, unescape, validate};

const OPERATIONS: [&str; 5] = ["beautify", "uglify", "escape", "unescape", "validate"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            let _ = writeln!(io::stderr(), "json-tools: {error}");
            ExitCode::from(1)
        }
    }
}

fn run(args: &[String]) -> Result<u8, String> {
    let operation = args.first().map(String::as_str).unwrap_or("");
    if !OPERATIONS.contains(&operation) {
        let _ = writeln!(
            io::stderr(),
            "json-tools: expected one of {}, got {:?}",
            OPERATIONS.join(", "),
            operation
        );
        return Ok(2);
    }

    let mut bytes = Vec::new();
    io::stdin()
        .lock()
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    // Match the JavaScript helper: invalid UTF-8 input is replaced rather than
    // aborting the operation.
    let input = String::from_utf8_lossy(&bytes);

    if operation == "validate" {
        let result = validate(&input);
        if result.ok {
            write_stdout(&format!("{}\n", result.message))?;
            return Ok(0);
        }
        write_stderr(&format!("{}\n", result.message))?;
        return Ok(1);
    }

    let output = match operation {
        "beautify" => {
            let indent = indent_for_setting(args.get(1).map(String::as_str));
            beautify(&input, indent.as_deref())
        }
        "uglify" => uglify(&input),
        "escape" => escape(&input),
        "unescape" => unescape(&input),
        _ => return Ok(2),
    };

    write_stdout(&output)?;
    Ok(0)
}

fn write_stdout(text: &str) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|error| error.to_string())
}

fn write_stderr(text: &str) -> Result<(), String> {
    let mut stderr = io::stderr().lock();
    stderr
        .write_all(text.as_bytes())
        .and_then(|()| stderr.flush())
        .map_err(|error| error.to_string())
}
