use std::collections::HashMap;
use std::fs::read_to_string;

fn get_nums_sorted_by_occurrences(input: &str) -> Vec<u64> {
    let mut count_map: HashMap<u64, usize> = HashMap::new();
    input
        .split_whitespace()
        .map(|n| n.parse().expect("to be a number"))
        .for_each(|n| {
            *count_map.entry(n).or_default() += 1;
        });

    let mut pairs: Vec<_> = count_map.into_iter().collect();
    pairs.sort_by_key(|p| p.1);
    pairs.into_iter().rev().map(|p| p.0).collect()
}

fn part_1(sorted_by_occurrences: &[u64]) -> u64 {
    sorted_by_occurrences.iter().take(3).product()
}

fn part_2(sorted_by_occurrences: &[u64]) -> u64 {
    sorted_by_occurrences.iter().rev().take(3).product()
}

fn main() {
    let input = read_to_string("inputs/day01").expect("to read input");
    let nums = get_nums_sorted_by_occurrences(&input);
    let result_part_1 = part_1(&nums);
    println!("result part 1: {result_part_1}");
    let result_part_2 = part_2(&nums);
    println!("result part 2: {result_part_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&get_nums_sorted_by_occurrences(INPUT)), 186276);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&get_nums_sorted_by_occurrences(INPUT)), 193050);
    }
}
