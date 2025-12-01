#!/bin/bash

# Fail on error
set -e

if [ -z "$1" ]; then
    echo "Usage: $0 <day_number>"
    echo "Example: $0 2"
    exit 1
fi

DAY=$(printf "%02d" "$1")
MODULE_NAME="day$(printf "%02d" "$1")"
PADDED_DAY=$(printf "%02d" "$1")

# Get the variables from the .env file
if [ -f .env ]; then
    set -a
    source .env
    set +a
else
    echo "No .env file found. What is your Advent of Code session key?"
    read AOC_SESSION_KEY
    echo "AOC_SESSION_KEY=$AOC_SESSION_KEY" > .env
fi

# Add module to main.rs if not already there
if ! grep -q "mod $MODULE_NAME;" src/main.rs; then
    # Insert the module declaration before the main function
    sed -i "/^fn main()/i mod $MODULE_NAME;" src/main.rs
fi

# Add the match arm to main.rs
if ! grep -q "\"$1\"" src/main.rs; then
    # Insert the match arm before the wildcard pattern
    sed -i "/_ => eprintln!/i \        \"$1\" => $MODULE_NAME::run(part)," src/main.rs
fi

# Create the day module if it doesn't exist
if [ ! -f "src/$MODULE_NAME.rs" ]; then
    cat > "src/$MODULE_NAME.rs" << EOF
use std::fs;
use aoc::*;

const INPUT_FILE: &str = "inputs/day${PADDED_DAY}/in.txt";
const EXAMPLE_FILE: &str = "inputs/day${PADDED_DAY}/ex.txt";

// Test configuration - update these with expected example answers
const EXPECTED_PART1: &str = "0";
const EXPECTED_PART2: &str = "0";

pub fn run(part: &str) {
    // Run tests first
    run_tests();

    let input = fs::read_to_string(INPUT_FILE)
        .unwrap_or_else(|_| panic!("Failed to read input file: {}", INPUT_FILE));

    match part {
        "1" => println!("Part 1: {}", part1(&input)),
        "2" => println!("Part 2: {}", part2(&input)),
        _ => eprintln!("Invalid part: {}. Use 1 or 2.", part),
    }
}

fn part1(_input: &str) -> String {
    // TODO: Implement part 1
    "0".to_string()
}

fn part2(_input: &str) -> String {
    // TODO: Implement part 2
    "0".to_string()
}

#[allow(dead_code)]
fn run_tests() {
    let example = fs::read_to_string(EXAMPLE_FILE)
        .unwrap_or_else(|_| panic!("Failed to read example file: {}", EXAMPLE_FILE));

    // Test part 1
    let result1 = part1(&example);
    assert_eq!(result1, EXPECTED_PART1, "Part 1 test failed. Expected '{}', got '{}'", EXPECTED_PART1, result1);

    // Test part 2
    let result2 = part2(&example);
    assert_eq!(result2, EXPECTED_PART2, "Part 2 test failed. Expected '{}', got '{}'", EXPECTED_PART2, result2);

    println!("[Day ${PADDED_DAY}] Tests passed!");
}
EOF

    echo "Created src/$MODULE_NAME.rs"
else
    echo "src/$MODULE_NAME.rs already exists"
fi

# Create the input file directories if they don't exist
mkdir -p "inputs/day${PADDED_DAY}"

# Download actual puzzle input
SHOULD_DOWNLOAD=false

if [ ! -f "inputs/day${PADDED_DAY}/in.txt" ]; then
    SHOULD_DOWNLOAD=true
elif [ ! -s "inputs/day${PADDED_DAY}/in.txt" ]; then
    echo "inputs/day${PADDED_DAY}/in.txt exists but is empty. Retrying download..."
    SHOULD_DOWNLOAD=true
else
    echo "inputs/day${PADDED_DAY}/in.txt already exists"
fi

if [ "$SHOULD_DOWNLOAD" = true ]; then
    curl -s "https://adventofcode.com/2025/day/$1/input" -H "cookie: session=$AOC_SESSION_KEY" > "inputs/day${PADDED_DAY}/in.txt"

    # If we downloaded an error page, delete it and create an empty file
    if head -n 1 "inputs/day${PADDED_DAY}/in.txt" | (grep -q "Please don't" || grep -q "Puzzle inputs" || grep -q "404"); then
        rm "inputs/day${PADDED_DAY}/in.txt"
        echo "Could not download puzzle input. Please add it manually to inputs/day${PADDED_DAY}/in.txt"
        touch "inputs/day${PADDED_DAY}/in.txt"
    else
        echo "Downloaded puzzle input to inputs/day${PADDED_DAY}/in.txt"
    fi
fi

# Create example input file
if [ ! -f "inputs/day${PADDED_DAY}/ex.txt" ]; then
    touch "inputs/day${PADDED_DAY}/ex.txt"
    echo "Created inputs/day${PADDED_DAY}/ex.txt (add example input here)"
else
    echo "inputs/day${PADDED_DAY}/ex.txt already exists"
fi

echo "Day $1 scaffolding ready!"
