mod frontend;

use crate::frontend::lexer::Lexer;
use crate::frontend::lr_parser;
use clap::{CommandFactory, Parser, error::ErrorKind};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Zara Compiler
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Files to compile that end with .zara
    #[arg(required_unless_present = "zen")]
    files: Vec<PathBuf>,
    /// Lexically analyze a file
    #[arg(short, long)]
    lex: bool,
    /// Print the zen of zara then exit
    #[arg(short, long)]
    zen: bool,
}

fn read_zara(path: &Path) -> Result<(String, String), ExitCode> {
    if path.extension().and_then(|ext| ext.to_str()) != Some("zara") {
        eprintln!(
            "ERROR: file {} does not have .zara extension",
            path.display()
        );
        return Err(ExitCode::from(2));
    }

    let source = fs::read_to_string(path).map_err(|err| {
        eprintln!("ERROR: failed to read file {}: {err}", path.display());
        ExitCode::from(2)
    })?;

    Ok((path.display().to_string(), source))
}

fn main() -> ExitCode {
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(e) => match e.kind() {
            ErrorKind::MissingRequiredArgument => {
                eprintln!("ERROR: no input files given\n");
                eprintln!("{}", Args::command().render_help());
                std::process::exit(2);
            }
            _ => e.exit(),
        },
    };

    if args.zen {
        println!("Zen Of Zara");
        println!("- If dogma doesn't guide us, what will?");
        println!("- S2l0dWt1IFN1Y2tz");
        return ExitCode::SUCCESS;
    }

    if args.lex {
        for file_path in &args.files {
            let (name, source) = match read_zara(file_path) {
                Ok(file) => file,
                Err(code) => return code,
            };

            println!("===========Lexical Analysis({name})==============");
            let lexer = Lexer::new(&name, &source);
            for token in lexer {
                println!("{token:?}");
            }
        }
        return ExitCode::SUCCESS;
    }

    for file_path in &args.files {
        let (name, source) = match read_zara(file_path) {
            Ok(file) => file,
            Err(code) => return code,
        };

        match lr_parser::parse(&name, &source) {
            Ok(ast) => println!("{ast:#?}"),
            Err(err) => {
                eprintln!("ERROR: {err}");
                return ExitCode::FAILURE;
            }
        }
    }

    ExitCode::SUCCESS
}
