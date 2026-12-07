mod frontend;

use crate::frontend::lexer::Lexer;
use crate::frontend::parser::parse_program;
use clap::{CommandFactory, Parser, error::ErrorKind};
use miette::Report;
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
    /// Parse a file and print its syntax tree
    #[arg(short, long)]
    parse: bool,
    /// Parse with the bottom-up shift-reduce demo parser and print the trace
    #[arg(long)]
    bottom_up: bool,
    /// Print the zen of zara then exit
    #[arg(short, long)]
    zen: bool,
}

fn read_source(file_path: &Path) -> Result<(String, String), ExitCode> {
    let ext = file_path.extension();
    if ext.is_none() || ext.unwrap() != "zara" {
        eprintln!(
            "ERROR: file {} does not have .zara extension",
            file_path.display()
        );
        return Err(ExitCode::from(2));
    }

    let source = match fs::read_to_string(file_path) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("ERROR: failed to read file {}: {err}", file_path.display());
            return Err(ExitCode::from(2));
        }
    };

    Ok((file_path.display().to_string(), source))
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
    if args.parse {
        for file_path in args.files {
            let (name, source) = match read_source(&file_path) {
                Ok(source) => source,
                Err(code) => return code,
            };
            match parse_program(&name, &source) {
                Ok(program) => println!("{program:#?}"),
                Err(err) => {
                    eprintln!("{:?}", Report::new(err));
                    return ExitCode::from(1);
                }
            }
        }
        return ExitCode::SUCCESS;
    }
    if args.bottom_up {
        for file_path in args.files {
            let (name, source) = match read_source(&file_path) {
                Ok(source) => source,
                Err(code) => return code,
            };
            match frontend::bottom_up::parse_program(&name, &source) {
                Ok(out) => {
                    for (i, step) in out.trace.iter().enumerate() {
                        println!(
                            "{:>3}. {:<50} | lookahead={:<12} | stack={}",
                            i + 1,
                            step.action,
                            step.lookahead,
                            step.stack
                        );
                    }
                    if !out.conflicts.is_empty() {
                        println!("=== Conflicts (resolved) ===");
                        for c in &out.conflicts {
                            println!("- {c}");
                        }
                    }
                    println!("=== AST ===");
                    println!("{:#?}", out.ast);
                }
                Err(err) => {
                    eprintln!("bottom-up parse error: {err}");
                    return ExitCode::from(1);
                }
            }
        }
        return ExitCode::SUCCESS;
    }
    if args.lex {
        for file_path in args.files {
            let (name, source) = match read_source(&file_path) {
                Ok(source) => source,
                Err(code) => return code,
            };
            println!(
                "===========Lexical Analysis({})==============",
                file_path.display()
            );
            let lexer = Lexer::new(&name, &source);
            for token in lexer {
                println!("{:?}", token);
            }
        }
        return ExitCode::SUCCESS;
    }
    ExitCode::SUCCESS
}
