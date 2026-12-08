fn part_1_shortest_sequence(barcode: &str) -> u64 {
    if barcode.chars().all(|c| c == '?') {
        return 1;
    }
    0
}

fn part_1(input: &str) -> u64 {
    0
}

fn part_2(input: &str) -> u64 {
    0
}

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
fn main() {
    let input = std::fs::read_to_string("inputs/day03").expect("to read input");
    let input = input.trim();
    let result_part_1 = part_1(input);
    println!("result part 1: {result_part_1}");
    let result_part_2 = part_2(input);
    println!("result part 2: {result_part_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT : &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 16);
    }

    #[test]
    fn test_part_1_shortest_sequence() {
        assert_eq!(part_1_shortest_sequence("rgbrgbrgbr"), 3);
        assert_eq!(part_1_shortest_sequence("?rv"), 2);
        assert_eq!(part_1_shortest_sequence("o??v???y"), 5);
        assert_eq!(part_1_shortest_sequence("??bg?v??"), 4);
        assert_eq!(part_1_shortest_sequence("??b?????"), 1);
        assert_eq!(part_1_shortest_sequence("???"), 1);
    }

    #[test]
    fn test_part_2() {
        // TODO: 
        assert_eq!(part_1(TEST_INPUT), 0);
    }
}
