use qa_diff::{compare, parse, Run};
use std::env;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::ExitCode;

fn read(path: &Path) -> Result<Run, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(BufReader::new(file)).map_err(|e| format!("{}: {e}", path.display()))
}

fn execute() -> Result<bool, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let usage = "Uso: qa-diff ANTES.tsv DEPOIS.tsv [--strict]";
    let (a, b, strict) = match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{usage}\nFormato: ID<TAB>PASS|FAIL|SKIP, sem cabeçalho.");
            return Ok(false);
        }
        [a, b] => (a, b, false),
        [a, b, flag] if flag == "--strict" => (a, b, true),
        _ => return Err(usage.into()),
    };
    let before = read(Path::new(a))?;
    let after = read(Path::new(b))?;
    let report = compare(&before, &after);
    for line in report.lines {
        println!("{line}");
    }
    println!(
        "Casos: {} -> {} | Alertas: {} | Falhas atuais: {}",
        before.len(),
        after.len(),
        report.alerts,
        report.failures
    );
    Ok(report.alerts > 0 || (strict && report.failures > 0))
}

fn main() -> ExitCode {
    match execute() {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("Erro: {e}");
            ExitCode::from(2)
        }
    }
}
