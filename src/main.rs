mod frontend;
mod symbol_table;

use crate::frontend::lexer::Lexer;
use crate::symbol_table::{Symbol, SymbolTable, ZaraType};
use clap::{CommandFactory, Parser, error::ErrorKind};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

/// Zara Compiler
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Files to compile that end with .zara
    #[arg(required_unless_present_any = ["zen", "sym"])]
    files: Vec<PathBuf>,
    /// Lexically analyze a file
    #[arg(short, long)]
    lex: bool,
    /// Demonstrate the Week 1 Symbol Table
    #[arg(short, long)]
    sym: bool,
    /// Print the zen of zara then exit
    #[arg(short, long)]
    zen: bool,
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

    if args.sym {
        run_symbol_table_demo();
        return ExitCode::SUCCESS;
    }

    if args.lex {
        for file_path in args.files {
            let ext = file_path.extension();
            if ext.is_none() || ext.unwrap() != "zara" {
                eprintln!(
                    "ERROR: file {} does not have .zara extension",
                    file_path.display()
                );
                std::process::exit(2);
            }
            let file = match fs::read_to_string(&file_path) {
                Ok(file) => file,
                Err(err) => {
                    eprintln!("ERROR: failed to read file {}: {err}", file_path.display());
                    std::process::exit(2);
                }
            };
            println!(
                "===========Lexical Analysis({})==============",
                file_path.display()
            );
            let name = file_path.display().to_string();
            let lexer = Lexer::new(&name, &file);
            for token in lexer {
                println!("{:?}", token);
            }
        }
        return ExitCode::SUCCESS;
    }

    ExitCode::SUCCESS
}

fn run_symbol_table_demo() {
    let mut sym_table = SymbolTable::new();

    println!("1. Adding global Zara variables ...");
    sym_table
        .add(Symbol::new_variable(
            "maxLimit",
            ZaraType::Integer,
            true,
            Some("100".into()),
        ))
        .unwrap();
    sym_table
        .add(Symbol::new_variable(
            "taxRate",
            ZaraType::Float,
            true,
            Some("0.16".into()),
        ))
        .unwrap();
    sym_table
        .add(Symbol::new_variable(
            "appName",
            ZaraType::String,
            true,
            Some("\"ZaraCompiler\"".into()),
        ))
        .unwrap();

    sym_table
        .add(Symbol::new_variable(
            "scores",
            ZaraType::Array {
                element_type: Box::new(ZaraType::Integer),
                size: Some(5),
            },
            false,
            None,
        ))
        .unwrap();

    sym_table
        .add(Symbol::new_variable(
            "callHistory",
            ZaraType::Stack {
                element_type: Box::new(ZaraType::String),
            },
            true,
            Some("[]".into()),
        ))
        .unwrap();

    println!("2. Adding subprogram 'calculateBonus'...");
    let params = vec![
        ("base".to_string(), ZaraType::Integer),
        ("rate".to_string(), ZaraType::Float),
    ];
    sym_table
        .add(Symbol::new_subprogram(
            "calculateBonus",
            params.clone(),
            ZaraType::Float,
        ))
        .unwrap();

    println!("3. Entering subprogram scope 'calculateBonus'...");
    sym_table.enter_scope();

    for (param_name, param_type) in params {
        sym_table
            .add(Symbol::new_variable(&param_name, param_type, true, None))
            .unwrap();
    }
    sym_table
        .add(Symbol::new_variable("bonus", ZaraType::Float, true, None))
        .unwrap();

    sym_table
        .add(Symbol::new_variable(
            "maxLimit",
            ZaraType::Integer,
            true,
            Some("50".into()),
        ))
        .unwrap();

    sym_table.dump();

    println!("4. Search n Retrieve symbols...");
    if sym_table.search("maxLimit") {
        let sym = sym_table.retrieve("maxLimit").unwrap();
        println!(
            "   Retrieved 'maxLimit': scope_level={}, value={:?}",
            sym.scope_level, sym.value
        );
    }

    println!("5. Updating 'scores' symbol...");
    sym_table
        .update("scores", Some("[10, 20, 30, 40, 50]".into()), true)
        .unwrap();
    let updated_scores = sym_table.retrieve("scores").unwrap();
    println!(
        "   Updated 'scores': initialized={}, value={:?}",
        updated_scores.initialized, updated_scores.value
    );

    println!("6. Testing duplicate declaration error (version 3) ");
    match sym_table.add(Symbol::new_variable("bonus", ZaraType::Integer, false, None)) {
        Ok(_) => println!("   Unexpectedly succeeded"),
        Err(e) => println!("   Caught expected error -> {}", e),
    }

    println!("7. Exiting subprogram scope...");
    sym_table.exit_scope().unwrap();
    sym_table.dump();
}
