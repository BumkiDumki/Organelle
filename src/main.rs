use std::{env, fs, io::{self, Write}, process::ExitCode};
use organelle::{translate, encode, decode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut mode = "auto";
    let mut path = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-e" | "--encode" => mode = "encode",
            "-d" | "--decode" => mode = "decode",
            "-h" | "--help" => { print_help(); return ExitCode::SUCCESS; }
            value if value.starts_with('-') => {
                eprintln!("Unknown option: {value}");
                print_help();
                return ExitCode::from(2);
            }
            value => path = Some(value.to_string()),
        }
    }

    if let Some(path) = path {
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) => { eprintln!("Could not read {path}: {error}"); return ExitCode::FAILURE; }
        };
        let mut failed = false;
        for (line_no, line) in content.lines().enumerate() {
            if line.trim().is_empty() { println!(); continue; }
            let result = match mode {
                "encode" => encode(line),
                "decode" => decode(line),
                _ => translate(line),
            };
            match result {
                Ok(value) => println!("{value}"),
                Err(error) => { eprintln!("Line {}: {error}", line_no + 1); failed = true; }
            }
        }
        return if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS };
    }

    println!("Organelle Translator");
    println!("Enter text/math to encode or Organelle code to decode. Use :q to quit.");
    let stdin = io::stdin();
    loop {
        print!("> ");
        if io::stdout().flush().is_err() { return ExitCode::FAILURE; }
        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {},
            Err(error) => { eprintln!("Input error: {error}"); return ExitCode::FAILURE; }
        }
        let input = line.trim();
        if input.eq_ignore_ascii_case(":q") || input.eq_ignore_ascii_case("quit") || input.eq_ignore_ascii_case("exit") { break; }
        if input.is_empty() { continue; }
        let result = match mode {
            "encode" => encode(input),
            "decode" => decode(input),
            _ => translate(input),
        };
        match result { Ok(value) => println!("{value}"), Err(error) => eprintln!("Error: {error}") }
    }
    ExitCode::SUCCESS
}

fn print_help() {
    println!("Organelle Translator\n\nUSAGE:\n  organelle [OPTIONS] [FILE]\n\nOPTIONS:\n  -e, --encode   Encode readable text/math\n  -d, --decode   Decode Organelle notation\n  -h, --help     Show this help\n\nWithout a file, starts interactive mode. Auto mode detects Organelle compartments.");
}
