use std::process;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <directory> <pattern>", args[0]);
        eprintln!("Example: {} /home/user .rs", args[0]);
        process::exit(1);
    }
}
