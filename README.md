# fyndra

A fast, recursive file finder for the command line. Search for files by name pattern across a directory tree with real-time progress feedback.

## Features

- Case-insensitive filename matching
- Recursive directory traversal (does not follow symlinks)
- Live spinner progress indicator while scanning
- Clean, structured error messages

## Installation

```bash
cargo install --path .
```

Or build and run directly:

```bash
cargo build --release
./target/release/fyndra <directory> <pattern>
```

## Usage

```
fyndra <directory> <pattern>
```

| Argument    | Description                                      |
|-------------|--------------------------------------------------|
| `directory` | Root directory to search from                    |
| `pattern`   | Substring to match against filenames (case-insensitive) |

### Examples

```bash
# Find all Rust source files under the current directory
fyndra . .rs

# Find all files containing "config" in their name
fyndra /etc config

# Find all markdown files in a project
fyndra ~/projects .md
```

## Library Usage

`fyndra` can also be used as a library in your own Rust project:

```rust
use fyndra::{
    progress::NoopReporter,
    searcher::{FileSearcher, SearchConfig},
};

let config = SearchConfig::new("/path/to/search", ".toml").unwrap();
let searcher = FileSearcher::new(config, NoopReporter);
let results = searcher.run();

for path in results {
    println!("{}", path.display());
}
```

Implement the `ProgressReporter` trait to plug in your own progress UI.

## Dependencies

| Crate       | Purpose                        |
|-------------|--------------------------------|
| `walkdir`   | Recursive directory traversal  |
| `indicatif` | Terminal spinner / progress bar |
| `thiserror` | Ergonomic error types          |

## Running Tests

```bash
cargo test
```

## License

MIT
