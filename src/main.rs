// main.rs for the stardate tool
//
// This program can operate in two modes:
// 1. ENCODE (no arguments): Gets the current local date, formats it into a single number
//    (e.g., August 30, 2025 becomes 8302025), and prints the hexadecimal equivalent.
// 2. DECODE (one argument): Takes a hexadecimal stardate and converts it back to
//    a readable date format (e.g., 7eadc9 becomes 8-30-2025).

// We use the 'chrono' crate to easily work with dates and times.
use chrono::{Datelike, Local};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Route logic based on the number of command-line arguments.
    match args.len() {
        // No arguments other than the program name: ENCODE mode.
        1 => encode_current_date(),
        // One argument: DECODE mode.
        2 => decode_stardate(&args[1]),
        // Any other number of arguments is invalid.
        _ => {
            eprintln!("Usage: {} [hex_stardate]", &args[0]);
        }
    }
}

/// Gets the current date and prints the hexadecimal stardate.
fn encode_current_date() {
    // Get the current date from the local system.
    let now = Local::now();
    let year = now.year();
    let month = now.month();
    let day = now.day();

    // Format the date parts into a single string.
    // The day is padded with a zero if it's a single digit (e.g., 5 becomes "05").
    let decimal_date_str = format!("{}{:02}{}", month, day, year);

    // Parse the string into an unsigned 64-bit integer.
    // This parse is safe because we just constructed the string from numbers.
    let decimal_date = decimal_date_str.parse::<u64>().unwrap();

    // Format the number as a lowercase hexadecimal string and print.
    let hex_date = format!("{:x}", decimal_date);
    println!("{}", hex_date);
}

/// Takes a hexadecimal string, decodes it, and prints the corresponding date.
fn decode_stardate(hex_input: &str) {
    // Validate that the input contains only valid hexadecimal characters (0-9, a-f, A-F).
    // This check handles special characters and letters greater than 'f'.
    if !hex_input.chars().all(|c| c.is_digit(16)) {
        eprintln!(
            "Error: Input '{}' contains invalid characters. Only 0-9 and A-F are allowed.",
            hex_input
        );
        return;
    }

    // Attempt to parse the hex string into a number. `from_str_radix` is case-insensitive
    // by default, so we don't need to convert the case manually.
    match u64::from_str_radix(hex_input, 16) {
        Ok(decimal_date) => {
            let decimal_str = decimal_date.to_string();

            // The decimal representation must be long enough for a minimal date like 1-01-1000 (1011000 -> 7 chars)
            // or 1-1-1 (111 -> invalid). A more practical minimum is M-DD-YYYY, e.g., 1012000 (5 chars).
            if decimal_str.len() < 5 {
                eprintln!("Error: Invalid stardate format '{}'. Too short.", hex_input);
                return;
            }

            // Split the string into parts. This is safe because of the length check above.
            let year_index = decimal_str.len() - 4;
            let year = &decimal_str[year_index..];
            let mdd_part = &decimal_str[..year_index];

            if mdd_part.len() < 2 {
                eprintln!(
                    "Error: Invalid stardate format '{}'. Missing day/month.",
                    hex_input
                );
                return;
            }

            let day_index = mdd_part.len() - 2;
            let day = &mdd_part[day_index..];
            let month = &mdd_part[..day_index];

            if month.is_empty() {
                eprintln!(
                    "Error: Invalid stardate format '{}'. Missing month.",
                    hex_input
                );
                return;
            }

            println!("{}-{}-{}", month, day, year);
        }
        Err(_) => {
            // This error is unlikely to be hit due to the check above, but it's kept
            // as a safeguard (e.g., for potential overflow on very large numbers).
            eprintln!("Error: Could not process hexadecimal input '{}'.", hex_input);
        }
    }
}
