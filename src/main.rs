use std::env;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

fn random_index(line_count: usize) -> io::Result<usize> {
    let mut random = File::open("/dev/urandom")?;
    let mut bytes = [0; size_of::<usize>()];

    // Discard the remainder of the random range to avoid modulo bias.
    let threshold = line_count.wrapping_neg() % line_count;
    loop {
        random.read_exact(&mut bytes)?;
        let value = usize::from_ne_bytes(bytes);
        if value >= threshold {
            return Ok(value % line_count);
        }
    }
}

fn print_random_line(path: &Path) -> Result<(), String> {
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    let lines: Vec<_> = contents.lines().collect();
    if lines.is_empty() {
        return Err(format!("{} has no lines", path.display()));
    }

    let index = random_index(lines.len())
        .map_err(|error| format!("could not choose a random line: {error}"))?;
    writeln!(io::stdout().lock(), "{}", lines[index])
        .map_err(|error| format!("could not write the selected line: {error}"))
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let path = match (args.next(), args.next()) {
        (Some(path), None) => path,
        _ => {
            eprintln!("Usage: random-wheel <file>");
            return ExitCode::from(2);
        }
    };

    match print_random_line(Path::new(&path)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("random-wheel: {error}");
            ExitCode::FAILURE
        }
    }
}
