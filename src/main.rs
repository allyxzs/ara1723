use ara1723::grafico::grafico_svg;
use ara1723::nucleo::{analyze, demo_input, parse_input, report_lines};
use ara1723::web::serve;
use std::process::ExitCode;

fn print_report(inp: &ara1723::nucleo::MatchInput) -> ExitCode {
    match analyze(inp) {
        Ok(r) => {
            println!("ARA 1723 — Tennis Match Notebook (demo, 2026-12-18)");
            for line in report_lines(&r) { println!("{}", line); }
            ExitCode::SUCCESS
        }
        Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1723 1.0.0"); ExitCode::SUCCESS }
        Some("demo") | None => print_report(&demo_input()),
        Some("match") => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1723 match exemplo/partida.json");
                return ExitCode::FAILURE;
            };
            match std::fs::read_to_string(path) {
                Ok(text) => print_report(&parse_input(&text)),
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
        },
        _ => {
            eprintln!("usage: ara1723 <demo|match <file.json>|grafico [out.svg]|serve|--version>");
            ExitCode::FAILURE
        }
    }
}
