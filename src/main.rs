use std::process;

use fyndra::{
    progress::SpinnerReporter,
    searcher::{FileSearcher, SearchConfig},
};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <directory> <pattern>", args[0]);
        eprintln!("Example: {} /home/user .rs", args[0]);
        process::exit(1);
    }

    let root = &args[1];
    let pattern = &args[2];

    let config = match SearchConfig::new(root, pattern.as_str()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };

    println!("🔍 Searching for '{}' in '{}'...\n", pattern, root);

    let searcher = FileSearcher::new(config, SpinnerReporter::new());
    let results = searcher.run();

    if results.is_empty() {
        println!("\nNo files found matching '{}'.", pattern);
    } else {
        println!("\n📄 Results:");
        for path in &results {
            println!("  {}", path.display());
        }
        println!("\n✅ Found {} file(s).", results.len());
    }
}
