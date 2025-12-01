// Common utilities for Advent of Code solutions

use std::collections::HashMap;

/// Parse a string into a Vec of lines, trimming whitespace
pub fn parse_lines(input: &str) -> Vec<&str> {
    input.lines().map(|line| line.trim()).filter(|line| !line.is_empty()).collect()
}

/// Parse a string into a Vec of integers
pub fn parse_ints(input: &str) -> Vec<i64> {
    input
        .lines()
        .filter_map(|line| line.trim().parse::<i64>().ok())
        .collect()
}

/// Split input by blank lines (useful for grouped data)
pub fn parse_blocks(input: &str) -> Vec<&str> {
    input.split("\n\n").map(|block| block.trim()).collect()
}

/// Parse a string of numbers separated by a delimiter
pub fn parse_numbers(input: &str, delimiter: char) -> Vec<i64> {
    input
        .split(delimiter)
        .filter_map(|s| s.trim().parse::<i64>().ok())
        .collect()
}

/// Parse a string of numbers separated by whitespace
pub fn parse_whitespace_numbers(input: &str) -> Vec<i64> {
    input
        .split_whitespace()
        .filter_map(|s| s.parse::<i64>().ok())
        .collect()
}

/// Parse input into clusters separated by blank lines, returning sums of integers in each cluster
pub fn parse_integer_clusters(input: &str) -> Vec<i64> {
    input
        .split("\n\n")
        .map(|block| {
            block
                .lines()
                .filter_map(|line| line.trim().parse::<i64>().ok())
                .sum()
        })
        .collect()
}

/// Sort a HashMap by value in descending order
pub fn sort_hashmap_by_value_desc<K: Ord + Clone, V: Ord + Clone>(
    map: HashMap<K, V>,
) -> Vec<(K, V)> {
    let mut vec: Vec<_> = map.into_iter().collect();
    vec.sort_by(|a, b| b.1.cmp(&a.1));
    vec
}

/// Sort a HashMap by value in ascending order
pub fn sort_hashmap_by_value_asc<K: Ord + Clone, V: Ord + Clone>(
    map: HashMap<K, V>,
) -> Vec<(K, V)> {
    let mut vec: Vec<_> = map.into_iter().collect();
    vec.sort_by(|a, b| a.1.cmp(&b.1));
    vec
}

/// Check if a coordinate is within bounds of a 2D grid
pub fn is_within_bounds(grid: &[Vec<char>], x: usize, y: usize) -> bool {
    y < grid.len() && x < grid[y].len()
}

/// Check if a coordinate is within bounds using signed integers
pub fn is_within_bounds_signed(grid: &[Vec<char>], x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && (y as usize) < grid.len() && (x as usize) < grid[y as usize].len()
}

/// Convert a grid string to a 2D vector of characters
pub fn grid_from_string(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

/// Calculate Manhattan distance between two points
pub fn manhattan_distance(x1: i64, y1: i64, x2: i64, y2: i64) -> i64 {
    (x1 - x2).abs() + (y1 - y2).abs()
}

/// Parse mixed digit/letter sequences like "10R5L20" into alternating integers and characters
/// Returns a Vec of either integers or single characters (as strings for simplicity)
pub fn parse_mixed_sequence(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current_num = String::new();

    for ch in input.chars() {
        if ch.is_ascii_digit() {
            current_num.push(ch);
        } else {
            if !current_num.is_empty() {
                result.push(current_num.clone());
                current_num.clear();
            }
            result.push(ch.to_string());
        }
    }

    if !current_num.is_empty() {
        result.push(current_num);
    }

    result
}

/// Direction vectors: [dx, dy]
/// Represents: right, down, left, up
pub const DIRECTIONS_4: &[(i64, i64)] = &[(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Direction vectors with 8 directions (including diagonals)
/// Represents: right, down-right, down, down-left, left, up-left, up, up-right
pub const DIRECTIONS_8: &[(i64, i64)] = &[
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// Apply wrapping to a coordinate that exceeds grid bounds
pub fn wrap_coordinate(pos: i64, size: i64) -> i64 {
    ((pos % size) + size) % size
}

/// Find a specific character in a grid
pub fn find_in_grid(grid: &[Vec<char>], target: char) -> Option<(usize, usize)> {
    for (y, row) in grid.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            if ch == target {
                return Some((x, y));
            }
        }
    }
    None
}

/// Calculate GCD (Greatest Common Divisor) of two numbers
pub fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a.abs()
}

/// Calculate LCM (Least Common Multiple) of two numbers
pub fn lcm(a: i64, b: i64) -> i64 {
    (a * b).abs() / gcd(a, b)
}

/// Calculate LCM of multiple numbers
pub fn lcm_multiple(numbers: &[i64]) -> i64 {
    numbers.iter().copied().reduce(lcm).unwrap_or(1)
}

pub fn color_green(text: &str) -> String {
    format!("\x1b[32m{}\x1b[0m", text)
}
pub fn color_red(text: &str) -> String {
    format!("\x1b[31m{}\x1b[0m", text)
}
pub fn color_yellow(text: &str) -> String {
    format!("\x1b[33m{}\x1b[0m", text)
}
pub fn color_blue(text: &str) -> String {
    format!("\x1b[34m{}\x1b[0m", text)
}
pub fn color_magenta(text: &str) -> String {
    format!("\x1b[35m{}\x1b[0m", text)
}
pub fn color_cyan(text: &str) -> String {
    format!("\x1b[36m{}\x1b[0m", text)
}
pub fn color_white(text: &str) -> String {
    format!("\x1b[37m{}\x1b[0m", text)
}
pub fn color_bold(text: &str) -> String {
    format!("\x1b[1m{}\x1b[0m", text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_lines() {
        let input = "line1\nline2\nline3";
        let result = parse_lines(input);
        assert_eq!(result, vec!["line1", "line2", "line3"]);
    }

    #[test]
    fn test_parse_lines_with_empty_lines() {
        let input = "line1\n\nline2\n";
        let result = parse_lines(input);
        assert_eq!(result, vec!["line1", "line2"]);
    }

    #[test]
    fn test_parse_lines_with_whitespace() {
        let input = "  line1  \n\tline2\t\n  line3  ";
        let result = parse_lines(input);
        assert_eq!(result, vec!["line1", "line2", "line3"]);
    }

    #[test]
    fn test_parse_ints() {
        let input = "1\n2\n3\n4\n5";
        let result = parse_ints(input);
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_parse_ints_mixed_content() {
        let input = "1\ninvalid\n2\n\n3";
        let result = parse_ints(input);
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_parse_blocks() {
        let input = "block1\nline2\n\nblock2\nline2\n\nblock3";
        let result = parse_blocks(input);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], "block1\nline2");
        assert_eq!(result[1], "block2\nline2");
        assert_eq!(result[2], "block3");
    }

    #[test]
    fn test_parse_numbers_with_delimiter() {
        let input = "1,2,3,4,5";
        let result = parse_numbers(input, ',');
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_parse_numbers_with_spaces() {
        let input = "1, 2, 3, 4, 5";
        let result = parse_numbers(input, ',');
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_parse_whitespace_numbers() {
        let input = "1 2 3\n4   5\n6\t7";
        let result = parse_whitespace_numbers(input);
        assert_eq!(result, vec![1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn test_parse_integer_clusters() {
        let input = "1\n2\n3\n\n4\n5\n\n6";
        let result = parse_integer_clusters(input);
        assert_eq!(result, vec![6, 9, 6]); // 1+2+3=6, 4+5=9, 6=6
    }

    #[test]
    fn test_parse_integer_clusters_with_invalid_lines() {
        let input = "1\ninvalid\n2\n\n3\nmore invalid\n4";
        let result = parse_integer_clusters(input);
        assert_eq!(result, vec![3, 7]); // 1+2=3, 3+4=7
    }

    #[test]
    fn test_sort_hashmap_by_value_desc() {
        let mut map = HashMap::new();
        map.insert("a", 3);
        map.insert("b", 1);
        map.insert("c", 2);

        let result = sort_hashmap_by_value_desc(map);
        assert_eq!(result[0].1, 3);
        assert_eq!(result[1].1, 2);
        assert_eq!(result[2].1, 1);
    }

    #[test]
    fn test_sort_hashmap_by_value_asc() {
        let mut map = HashMap::new();
        map.insert("a", 3);
        map.insert("b", 1);
        map.insert("c", 2);

        let result = sort_hashmap_by_value_asc(map);
        assert_eq!(result[0].1, 1);
        assert_eq!(result[1].1, 2);
        assert_eq!(result[2].1, 3);
    }

    #[test]
    fn test_is_within_bounds() {
        let grid = vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ];

        assert!(is_within_bounds(&grid, 0, 0));
        assert!(is_within_bounds(&grid, 2, 2));
        assert!(!is_within_bounds(&grid, 3, 0));
        assert!(!is_within_bounds(&grid, 0, 3));
        assert!(!is_within_bounds(&grid, 3, 3));
    }

    #[test]
    fn test_is_within_bounds_signed() {
        let grid = vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ];

        assert!(is_within_bounds_signed(&grid, 0, 0));
        assert!(is_within_bounds_signed(&grid, 2, 2));
        assert!(!is_within_bounds_signed(&grid, 3, 0));
        assert!(!is_within_bounds_signed(&grid, 0, 3));
        assert!(!is_within_bounds_signed(&grid, -1, 0));
        assert!(!is_within_bounds_signed(&grid, 0, -1));
    }

    #[test]
    fn test_grid_from_string() {
        let input = "abc\ndef\nghi";
        let result = grid_from_string(input);

        assert_eq!(result.len(), 3);
        assert_eq!(result[0], vec!['a', 'b', 'c']);
        assert_eq!(result[1], vec!['d', 'e', 'f']);
        assert_eq!(result[2], vec!['g', 'h', 'i']);
    }

    #[test]
    fn test_grid_from_string_with_empty_lines() {
        let input = "ab\n\ncd";
        let result = grid_from_string(input);

        assert_eq!(result.len(), 3);
        assert_eq!(result[0], vec!['a', 'b']);
        assert_eq!(result[1], vec![]);
        assert_eq!(result[2], vec!['c', 'd']);
    }

    #[test]
    fn test_manhattan_distance() {
        assert_eq!(manhattan_distance(0, 0, 3, 4), 7);
        assert_eq!(manhattan_distance(1, 1, 1, 1), 0);
        assert_eq!(manhattan_distance(-1, -1, 1, 1), 4);
        assert_eq!(manhattan_distance(5, 10, 5, 10), 0);
    }

    #[test]
    fn test_parse_mixed_sequence() {
        let input = "10R5L20";
        let result = parse_mixed_sequence(input);
        assert_eq!(result, vec!["10", "R", "5", "L", "20"]);
    }

    #[test]
    fn test_parse_mixed_sequence_no_numbers() {
        let input = "RRLLRR";
        let result = parse_mixed_sequence(input);
        assert_eq!(result, vec!["R", "R", "L", "L", "R", "R"]);
    }

    #[test]
    fn test_parse_mixed_sequence_no_letters() {
        let input = "12345";
        let result = parse_mixed_sequence(input);
        assert_eq!(result, vec!["12345"]);
    }

    #[test]
    fn test_wrap_coordinate() {
        assert_eq!(wrap_coordinate(5, 10), 5);
        assert_eq!(wrap_coordinate(15, 10), 5);
        assert_eq!(wrap_coordinate(-5, 10), 5);
        assert_eq!(wrap_coordinate(-15, 10), 5);
    }

    #[test]
    fn test_find_in_grid() {
        let grid = vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ];

        assert_eq!(find_in_grid(&grid, 'a'), Some((0, 0)));
        assert_eq!(find_in_grid(&grid, 'e'), Some((1, 1)));
        assert_eq!(find_in_grid(&grid, 'i'), Some((2, 2)));
        assert_eq!(find_in_grid(&grid, 'z'), None);
    }

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(100, 50), 50);
        assert_eq!(gcd(17, 19), 1); // coprime
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(-48, 18), 6); // handles negatives
    }

    #[test]
    fn test_lcm() {
        assert_eq!(lcm(4, 6), 12);
        assert_eq!(lcm(21, 6), 42);
        assert_eq!(lcm(12, 18), 36);
        assert_eq!(lcm(1, 100), 100);
    }

    #[test]
    fn test_lcm_multiple() {
        assert_eq!(lcm_multiple(&[4, 6, 8]), 24);
        assert_eq!(lcm_multiple(&[2, 3, 4, 5]), 60);
        assert_eq!(lcm_multiple(&[10]), 10);
    }
}
