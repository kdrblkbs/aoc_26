use itertools::Itertools;

use std::collections::HashMap;
use std::collections::HashSet;

fn shortest_sequence(barcode: &str) -> u64 {
    let instructions = to_instructions(barcode);
    for instruction in instructions {
        let barcode_chars = barcode.chars().collect::<Vec<char>>();
        let instruction_chars = instruction.chars().collect::<Vec<char>>();
        let mut found_shortest_instruction = true;
        for (i, item) in barcode_chars.iter().enumerate() {
            //for i in 0..barcode_chars.len() {
            let instruction_code_index = i.rem_euclid(instruction_chars.len());
            let current_bar_code_char = *item;
            let current_instruction_char = instruction_chars[instruction_code_index];
            let are_equal = current_bar_code_char == current_instruction_char;
            if !are_equal {
                found_shortest_instruction = false;
                break;
            }
        }

        if found_shortest_instruction {
            return instruction.len() as u64;
        }
    }
    panic!("we should never end up here")
}

fn shortest_sequence_part_2(barcode: &str) -> u64 {
    let chars: Vec<char> = barcode.chars().collect();

    let length = chars.len();
    for l in 1..length {
        let mut results: HashMap<usize, HashSet<char>> = HashMap::new();
        for (i, c) in chars.iter().enumerate() {
            let bucket = i.rem_euclid(l);
            if let std::collections::hash_map::Entry::Vacant(e) = results.entry(bucket) {
                let mut temp = HashSet::new();
                if *c != '?' {
                    temp.insert(*c);
                }
                e.insert(temp);
            } else {
                if *c != '?' {
                    results.entry(bucket).and_modify(|h| _ = h.insert(*c));
                }
            }
        }
        if results.values().all(|h| h.is_empty() || h.len() == 1) {
            return l as u64;
        }
    }
    panic!("we should never end up here");
}

fn to_instructions(barcode: &str) -> Vec<String> {
    let mut instructions = Vec::new();
    for i in 0..barcode.len() {
        let current = barcode[0..i + 1].to_string();
        instructions.push(current);
    }
    instructions
}

fn to_barcodes(barcode: &str) -> Vec<String> {
    let mut barcodes = Vec::new();

    let chars: Vec<char> = barcode.chars().collect();
    if !chars.contains(&'?') {
        barcodes.push(barcode.to_string());
        return barcodes;
    }

    if chars.iter().all(|c| *c == '?') {
        let mut rrrrs = String::new();
        for _ in 0..barcode.len() {
            rrrrs.push('r');
        }
        barcodes.push(rrrrs);
        return barcodes;
    }

    let mut wildcard_indicies: Vec<usize> = Vec::new();
    let mut chars_set: Vec<char> = Vec::new();
    for (i, c) in chars.iter().enumerate() {
        if *c == '?' {
            wildcard_indicies.push(i);
            continue;
        }
        if !chars_set.contains(c) {
            chars_set.push(*c);
        }
    }

    let mut sets: Vec<Vec<char>> = Vec::new();
    for _ in 0..wildcard_indicies.len() {
        sets.push(chars_set.clone());
    }
    let combos: Vec<Vec<char>> = sets
        .into_iter()
        .map(|s| s.into_iter())
        .multi_cartesian_product()
        .collect();

    for combo in combos {
        let mut copy = chars.clone();
        for i in 0..wildcard_indicies.len() {
            copy[wildcard_indicies[i]] = combo[i];
        }
        let mut new = String::new();
        for c in copy {
            new.push(c);
        }
        barcodes.push(new);
    }

    barcodes
}

fn part_1(barcodes_from_input: &str) -> u64 {
    let mut minimals: Vec<u64> = Vec::new();
    let barcodes_from_input: Vec<&str> = barcodes_from_input.split_whitespace().collect();
    for barcode in barcodes_from_input {
        let mut minimal = u64::MAX;
        let barcodes = to_barcodes(barcode);
        for item in barcodes {
            let shortest = shortest_sequence(&item);
            if shortest < minimal {
                minimal = shortest;
            }
        }
        if minimal == u64::MAX {
            panic!("jumP!!!!");
        }
        minimals.push(minimal);
    }

    minimals.iter().sum()
}

fn part_2(input: &str) -> u64 {
    let barcde = input.split_whitespace().join("");
    shortest_sequence_part_2(&barcde)
}

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
fn main() {
    let input = std::fs::read_to_string("inputs/day04").expect("to read input");
    let input = input.trim();
    let result_part_1 = part_1(input);
    println!("result part 1: {result_part_1}");
    let result_part_2 = part_2(input);
    println!("result part 2: {result_part_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const TEST_INPUT_PART_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 16);
    }

    #[test]
    fn test_part_1_shortest_sequence() {
        assert_eq!(shortest_sequence("rgbrgbrgbr"), 3);
        assert_eq!(shortest_sequence("vrv"), 2);
        assert_eq!(shortest_sequence("ovyvoovy"), 5);
        assert_eq!(shortest_sequence("bvbgbvbg"), 4);
        assert_eq!(shortest_sequence("bbbbbbbb"), 1);
        assert_eq!(shortest_sequence("rrr"), 1);
    }

    #[test]
    fn test_part_1_to_instructions() {
        let instructions = to_instructions("rgbrgbrgbr");
        assert_eq!(instructions[0], "r".to_string());
        assert_eq!(instructions[1], "rg".to_string());
        assert_eq!(instructions[2], "rgb".to_string());
        assert_eq!(instructions[3], "rgbr".to_string());
        assert_eq!(instructions[4], "rgbrg".to_string());
        assert_eq!(instructions[5], "rgbrgb".to_string());
        assert_eq!(instructions[6], "rgbrgbr".to_string());
        assert_eq!(instructions[7], "rgbrgbrg".to_string());
        assert_eq!(instructions[8], "rgbrgbrgb".to_string());
        assert_eq!(instructions[9], "rgbrgbrgbr".to_string());

        let instructions = to_instructions("vrv");
        assert_eq!(instructions[0], "v".to_string());
        assert_eq!(instructions[1], "vr".to_string());
        assert_eq!(instructions[2], "vrv".to_string());
    }

    #[test]
    fn test_part_1_to_barcodes() {
        let barcodes = to_barcodes("rgbrgbrgbr");
        assert_eq!(barcodes[0], "rgbrgbrgbr".to_string());

        let barcodes = to_barcodes("?rv");
        assert_eq!(barcodes[0], "rrv".to_string());
        assert_eq!(barcodes[1], "vrv".to_string());

        let barcodes = to_barcodes("o??v???y");
        assert!(barcodes.contains(&"ovyvoovy".to_string()));

        let barcodes = to_barcodes("??bg?v??");
        assert!(barcodes.contains(&"bvbgbvbg".to_string()));

        let barcodes = to_barcodes("??b?????");
        assert_eq!(barcodes[0], "bbbbbbbb".to_string());

        let barcodes = to_barcodes("???");
        assert_eq!(barcodes[0], "rrr".to_string());
    }

    #[test]
    fn test_part_2_shortest_sequence() {
        assert_eq!(shortest_sequence_part_2("?rv"), 2);
        assert_eq!(shortest_sequence_part_2("o??v???y"), 5);
        assert_eq!(shortest_sequence_part_2("??bg?v??"), 4);
        assert_eq!(shortest_sequence_part_2("??b?????"), 1);
        assert_eq!(shortest_sequence_part_2("???"), 1);
        assert_eq!(
            shortest_sequence_part_2(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT_PART_2), 16);
    }
}
