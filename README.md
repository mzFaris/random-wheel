# random-wheel

A Rust CLI that prints one uniformly random line from a UTF-8 text file. It reads the file in two passes and only stores the selected line in memory beyond a fixed-size buffer.

## Usage

Run from the project directory with Rust 1.85 or later on a system with `/dev/urandom`. If you use Devenv, run `devenv shell` first to load the Rust toolchain.

```sh
cargo run -- path/to/file.txt
```

Blank lines are eligible. An empty file produces an error.
