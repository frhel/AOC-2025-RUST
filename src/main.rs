use std::env;

mod day01;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <day> [part]", args[0]);
        eprintln!("Example: {} 1     (runs both parts)", args[0]);
        eprintln!("Example: {} 1 2   (runs part 2 only)", args[0]);
        std::process::exit(1);
    }

    let day = &args[1];
    let part = if args.len() == 2 {
        None
    } else {
        Some(args[2].as_str())
    };

    run_day(day, part);
}

// Map of day number to runner function
fn get_day_runner(day: &str) -> Option<fn(&str)> {
    match day {
        "1" => Some(day01::run),
        _ => None,
    }
}

fn run_day(day: &str, part: Option<&str>) {
    match get_day_runner(day) {
        Some(runner) => {
            match part {
                None => {
                    // Run both parts
                    runner("1");
                    runner("2");
                }
                Some(p) => runner(p),
            }
        }
        None => eprintln!("Day {} not implemented yet", day),
    }
}
