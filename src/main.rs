use std::{
    ffi::OsString,
    process::{Command, ExitCode},
};
fn parse(args: &[OsString]) -> Result<(OsString, bool), &'static str> {
    let mut program = None;
    let mut preview = false;
    let mut remaining = args.iter();
    while let Some(arg) = remaining.next() {
        if arg == "--atto" && program.is_none() {
            program = Some(
                remaining
                    .next()
                    .filter(|p| !p.is_empty())
                    .ok_or("missing Atto CLI path")?
                    .clone(),
            );
        } else if arg == "--print-command" && !preview {
            preview = true
        } else {
            return Err("usage: atto-lsp [--atto PATH] [--print-command]");
        }
    }
    Ok((program.unwrap_or_else(|| "atto".into()), preview))
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (program, preview) = match parse(&args) {
        Ok(value) => value,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if preview {
        println!("{} lsp --stdio", program.to_string_lossy());
        return ExitCode::SUCCESS;
    }
    match Command::new(program).args(["lsp", "--stdio"]).status() {
        Ok(status) => ExitCode::from(
            status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .unwrap_or(1),
        ),
        Err(e) => {
            eprintln!("could not launch Atto CLI: {e}");
            ExitCode::from(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_path_with_spaces_without_shell_splitting() {
        let (path, preview) = parse(&[
            "--atto".into(),
            "a path/atto".into(),
            "--print-command".into(),
        ])
        .unwrap();
        assert_eq!(path, "a path/atto");
        assert!(preview);
        assert!(parse(&["--atto".into()]).is_err());
    }
}
