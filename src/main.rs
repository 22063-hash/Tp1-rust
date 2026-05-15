mod parser;
mod stats;

use parser::ParseOutcome;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: cargo run -- <log_file_path>");
        process::exit(1);
    }

    let file_path = &args[1];

    let content = match fs::read_to_string(file_path) {
        Ok(data) => data,
        Err(error) => {
            eprintln!("Error: cannot read file '{}': {}", file_path, error);
            process::exit(1);
        }
    };

    let mut failed_events = Vec::new();
    let mut ignored_or_malformed = 0;
    let mut total_lines = 0;

    for line in content.lines() {
        total_lines += 1;

        match parser::parse_line(line) {
            ParseOutcome::Failed(event) => failed_events.push(event),
            ParseOutcome::Ignored | ParseOutcome::Malformed => {
                ignored_or_malformed += 1;
            }
        }
    }

    let ip_counts = stats::count_by_ip(&failed_events);
    let user_counts = stats::count_by_user(&failed_events);

    println!("TP1 Secure Log Analyzer");
    println!("Input file: {}", file_path);
    println!("Summary:");
    println!("- Total lines read: {}", total_lines);
    println!("- Failed login events: {}", failed_events.len());
    println!("- Ignored or malformed lines: {}", ignored_or_malformed);

    println!("Top source IPs:");
    for (index, (ip, count)) in ip_counts.iter().enumerate() {
        println!("{}. {} -> {} failed attempts", index + 1, ip, count);
    }

    println!("Top targeted users:");
    for (index, (user, count)) in user_counts.iter().enumerate() {
        println!("{}. {} -> {} failed attempts", index + 1, user, count);
    }
}
