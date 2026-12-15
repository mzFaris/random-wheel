use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, Write};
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

fn print_random_line(path: &Path) -> io::Result<()> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut line_count = 0;
    while reader.skip_until(b'\n')? != 0 {
        line_count += 1;
    }
    if line_count == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file has no lines",
        ));
    }

    let index = random_index(line_count)?;
    reader.rewind()?;
    for _ in 0..index {
        if reader.skip_until(b'\n')? == 0 {
            break;
        }
    }

    let mut line = String::new();
    reader.read_line(&mut line)?;
    let line = line
        .lines()
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "selected line is missing"))?;
    writeln!(io::stdout().lock(), "{line}")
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

    let path = Path::new(&path);
    match print_random_line(path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("random-wheel: {}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}
