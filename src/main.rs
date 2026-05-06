use std::env::args;
use std::io::{self, BufRead, Read, BufReader};
use stf::fs::File;

fn main() {
    let args: Vec<String> = args().collect();
    println!("args: {:?}", args);

    if args.len() > 1 {
        println!("Usage: lox-interpreter [script]");
        std::process::exit(64);
    } else if args.len() == 1 {
        run_file(&args[1]).expect("Could not run file.");
    } else {
        run_prompt();
    }
}

fn run_file(_: &String) -> Result<()> {
    // let f = File::open(path)?;
    // let mut buf = Vec::new();
    // let mut reader = BufReader::new(f);
    // reader.read_to_end(&mut buf);

    // run(&buf);

    let buf = std::fs::read_to_string(path)?;
    match run(buf.as_str()) {
        Ok(_) => {};
        Err(m) => {
            report(m, "".to_string());
        }
    }
    Ok(())
}

fn run_prompt() {
    let stdin = io::stdin();
    print!("> ");
    for line in stdin.lock().lines() {
        if let Ok(line) = {
            if line.is_empty() {
                break;
            }
            match run(line.as_str()) {
                Ok(_) => {}
                Err(m) => {
                    report(m, "".to_string());
                }
            }
        } else {
            break;
        }
    }
} 

#[derive(Debug)]
struct LoxError {
    line: usize,
    message: String,
}

fn run(source: &[u8]) -> Result<(), String>{
    let scanner = Scanner { source };
    let tokens = scanner.scan_tokens();

    for token in tokens {
        println!("{:?}", token);
    }

    Ok(())
}

struct Lox {
    had_error: bool;
}

impl Lox {
    pub fn error(&mut self, line: usize, message: String)
}

pub fn error(&mut self, line: usize, message: String) -> LoxError {
    LoxError { line, message }
}

pub fn report(err: LoxError, loc: String) {
    eprintln!("[line {}] Error{}: {}", err.line, loc, err.message);
}



