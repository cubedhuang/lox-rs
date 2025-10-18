mod error;
mod expr;
mod parser;
mod scanner;
mod token;

use std::{
    env, fs,
    io::{self, Write},
    process,
};

use crate::{error::LoxError, parser::Parser, scanner::Scanner};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => run_prompt(),
        2 => run_file(&args[0]),
        _ => {
            println!("Usage: rlox [script]");
            process::exit(64);
        }
    }
}

fn run_file(path: &str) {
    match fs::read_to_string(path) {
        Ok(src) => match run(src) {
            Err(error) => println!("{error:?}"),
            _ => (),
        },
        Err(error) => println!("Error reading file: {error}"),
    }
}

fn run_prompt() {
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                // remove newline
                input.pop();

                if input == "exit" || input == "quit" {
                    break;
                }

                if let Err(errors) = run(input) {
                    for error in errors {
                        println!("{error}");
                    }
                }
            }
            Err(error) => println!("Error reading input: {error}"),
        }
    }
}

fn run(src: String) -> Result<(), Vec<LoxError>> {
    let mut scanner = Scanner::new(src);
    let tokens = scanner.scan_tokens()?;

    let mut parser = Parser::new(tokens);
    let expression = match parser.parse() {
        Ok(expr) => Ok(expr),
        Err(error) => Err(vec![error]),
    }?;

    dbg!(expression);

    Ok(())
}
