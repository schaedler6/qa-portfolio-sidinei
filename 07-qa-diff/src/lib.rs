use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::BufRead;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    Skip,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pass => "PASS",
            Self::Fail => "FAIL",
            Self::Skip => "SKIP",
        })
    }
}

pub type Run = BTreeMap<String, Status>;

pub fn parse(input: impl BufRead) -> Result<Run, String> {
    let mut run = Run::new();
    for (i, line) in input.lines().enumerate() {
        let at = |msg: &str| format!("linha {}: {msg}", i + 1);
        let line = line.map_err(|e| at(&e.to_string()))?;
        let line = if i == 0 {
            line.trim_start_matches('\u{feff}')
        } else {
            &line
        };
        if line.trim().is_empty() {
            continue;
        }
        let (id, value) = line
            .split_once('\t')
            .ok_or_else(|| at("esperado ID, tabulação e resultado"))?;
        if id.is_empty() || id.trim() != id || id.chars().any(char::is_control) {
            return Err(at("identificador inválido"));
        }
        let status = match value {
            "PASS" => Status::Pass,
            "FAIL" => Status::Fail,
            "SKIP" => Status::Skip,
            _ => return Err(at("esperado PASS, FAIL ou SKIP")),
        };
        if run.insert(id.to_owned(), status).is_some() {
            return Err(at(&format!("identificador repetido: {id}")));
        }
    }
    if run.is_empty() {
        return Err("nenhum caso de teste".into());
    }
    Ok(run)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub lines: Vec<String>,
    pub alerts: usize,
    pub failures: usize,
}

fn label(s: Option<Status>) -> String {
    s.map_or_else(|| "ausente".into(), |v| v.to_string())
}

pub fn compare(before: &Run, after: &Run) -> Report {
    use Status::*;
    let ids: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let mut report = Report {
        lines: Vec::new(),
        alerts: 0,
        failures: after.values().filter(|&&s| s == Fail).count(),
    };
    for id in ids {
        let old = before.get(id).copied();
        let new = after.get(id).copied();
        let (kind, alert) = match (old, new) {
            (Some(Pass), Some(Fail)) => ("REGRESSÃO", true),
            (Some(Fail), Some(Pass)) => ("CORRIGIDO", false),
            (Some(Fail), Some(Fail)) => ("FALHA PERSISTENTE", false),
            (Some(_), None) => ("REMOVIDO", true),
            (Some(Skip), Some(Skip)) | (Some(Pass), Some(Pass)) => continue,
            (Some(_), Some(Skip)) => ("IGNORADO", true),
            (Some(Skip), Some(Pass)) => ("RETOMADO", false),
            (Some(Skip), Some(Fail)) => ("RETOMADO COM FALHA", true),
            (None, Some(Fail)) => ("NOVO COM FALHA", true),
            (None, Some(_)) => ("NOVO", false),
            (None, None) => continue,
        };
        if alert {
            report.alerts += 1;
        }
        report.lines.push(format!(
            "[{kind}] {id} | {} -> {}",
            label(old),
            label(new)
        ));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use Status::*;

    #[test]
    fn windows_and_unicode() {
        let run = parse("\u{feff}ação 1\tPASS\r\n\r\n".as_bytes()).unwrap();
        assert_eq!(run["ação 1"], Pass);
    }

    #[test]
    fn rejects_malformed_input() {
        for data in ["", "\n", "a PASS", "\tPASS", "a\tOK", "a\tFAIL\tx", " a\tPASS"] {
            assert!(parse(data.as_bytes()).is_err(), "{data:?}");
        }
    }

    #[test]
    fn duplicate_reports_line_number() {
        let err = parse("a\tPASS\na\tFAIL".as_bytes()).unwrap_err();
        assert!(err.contains("linha 2"));
    }

    #[test]
    fn stable_order_and_totals() {
        let old = parse("z\tFAIL\na\tPASS\nb\tFAIL".as_bytes()).unwrap();
        let new = parse("b\tFAIL\nz\tPASS\na\tFAIL".as_bytes()).unwrap();
        let result = compare(&old, &new);
        assert_eq!((result.alerts, result.failures), (1, 2));
        assert_eq!(result.lines[0], "[REGRESSÃO] a | PASS -> FAIL");
        assert!(result.lines[1].contains("PERSISTENTE"));
        assert!(result.lines[2].contains("CORRIGIDO"));
    }

    #[test]
    fn checks_every_transition() {
        let states = [None, Some(Pass), Some(Fail), Some(Skip)];
        let expected = [
            [false, false, true, false],
            [true, false, true, true],
            [true, false, false, true],
            [true, false, true, false],
        ];
        let run = |s: Option<Status>| -> Run {
            s.into_iter().map(|v| ("t".to_string(), v)).collect()
        };
        for (i, old) in states.iter().enumerate() {
            for (j, new) in states.iter().enumerate() {
                let r = compare(&run(*old), &run(*new));
                assert_eq!(r.alerts > 0, expected[i][j], "{old:?} -> {new:?}");
            }
        }
    }
}
