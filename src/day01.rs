use std::fs;
use regex::Regex;
use aoc;

const INPUT_FILE: &str = "inputs/day01/in.txt";
const EXAMPLE_FILE: &str = "inputs/day01/ex.txt";

// Test configuration - update these with expected example answers
const EXPECTED_PART1: &str = "3";
const EXPECTED_PART2: &str = "6";

const STARTING_POS: i32 = 50;

struct Instruction {
    dir: String,
    count: i32,
}



pub fn run(part: &str) {
    // Run tests first
    run_tests(part);

    let input = fs::read_to_string(INPUT_FILE)
        .unwrap_or_else(|_| panic!("Failed to read input file: {}", INPUT_FILE));


    let instructions = parse_input(input);

    // Start time measurement using rust builtin time functions
    let start_time = std::time::Instant::now();
    match part {
        "1" => println!("Part 1: {}", part1(&instructions)),
        "2" => println!("Part 2: {}", part2(&instructions)),
        _ => eprintln!("Invalid part: {}. Use 1 or 2.", part),
    }
    let duration = start_time.elapsed();
    println!("Time elapsed: {:?}", duration);
}

fn part1(instructions: &[Instruction]) -> String {
    // TODO: Implement part 1
    let mut pos = STARTING_POS;
    let mut count = 0;
    instructions.iter().for_each(|inst| {
        pos = adjust_position(pos, &inst.dir, inst.count);
        pos %= 100;
        if pos < 0 {
            pos += 100;
        }
        if pos == 0 {
            count += 1;
        }
    });
    count.to_string()
}

fn part2(instructions: &[Instruction]) -> String {
    // TODO: Implement part 2
    let mut pos: i32 = STARTING_POS;
    let mut count = 0;

    
    instructions.iter().for_each(|inst| {
        let mut dir_modifier = 1;
        if inst.dir == "L" {
            dir_modifier = -1;
        }
        (0..inst.count).for_each(|_| {
            pos += dir_modifier;
            if pos >= 100 {
                pos -= 100;
            } else if pos < 0 {
                pos += 100;
            }
            if pos == 0 {
                count += 1;
            }
        });
    });
    count.to_string()
}

fn adjust_position(current: i32, direction: &str, count: i32) -> i32 {
    match direction {
        "R" => current + count,
        "L" => current - count,
        _ => panic!("Invalid direction: {}", direction),
    }
}

fn parse_input(input: String) -> Vec<Instruction> {
    let re = Regex::new(r"([A-Z])(\d+)").unwrap();
    input
        .lines()
        .map(|line| {
            let caps = re.captures(line).expect("Invalid instruction format");
            Instruction {
                dir: caps[1].to_string(),
                count: caps[2].parse().expect("Invalid count"),
            }
        })
        .collect()
}

#[allow(dead_code)]
fn run_tests(part: &str) {
    let example = fs::read_to_string(EXAMPLE_FILE)
        .unwrap_or_else(|_| panic!("Failed to read example file: {}", EXAMPLE_FILE));

    let instructions = parse_input(example);

    // Test part 1
    if part == "1" {
        let result1 = part1(&instructions);
        print!("[Day 01] Running Part 1 test...");
        assert_eq!(result1, EXPECTED_PART1, "Part 1 test failed. Expected '{}', got '{}'", EXPECTED_PART1, result1);
        // Color the output green for passed test
        print!(" {}\n", aoc::color_green("[OK]"));
        return;
    }
    
    // Test part 2
    if part == "2" {
        print!("[Day 01] Running Part 2 test...");
        let result2 = part2(&instructions);
        assert_eq!(result2, EXPECTED_PART2, "Part 2 test failed. Expected '{}', got '{}'", EXPECTED_PART2, result2);
        // Color the output green for passed test
        print!(" {}\n", aoc::color_green("[OK]"));
        return;
    }
}
