fn part_1_shortest_sequence(barcode: &str) -> u64 {
    let instructions = to_instructions(barcode);
    println!("{barcode} -> {instructions:?}");
    // TODO:
    0
}

fn to_instructions(barcode: &str) -> Vec<String> {
    let mut instructions = Vec::new();
    for i in 0..(barcode.len().div_ceil(2)) {
        let current = barcode[0..i+1].to_string();
        instructions.push(current);
    }
    instructions
}

fn part_1(barcode: &str) -> u64 {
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

    //#[test]
    //fn test_part_1() {
    //    assert_eq!(part_1(TEST_INPUT), 16);
    //}

    #[test]
    fn test_part_1_shortest_sequence() {
        assert_eq!(part_1_shortest_sequence("rgbrgbrgbr"), 3);
        //assert_eq!(part_1_shortest_sequence("?rv"), 2);
        //assert_eq!(part_1_shortest_sequence("o??v???y"), 5);
        //assert_eq!(part_1_shortest_sequence("??bg?v??"), 4);
        //assert_eq!(part_1_shortest_sequence("??b?????"), 1);
        //assert_eq!(part_1_shortest_sequence("???"), 1);
    }

    #[test]
    fn test_part_1_to_instructions() {
        // rgbrgbrgbr
        let instructions = to_instructions("rgbrgbrgbr");
        assert_eq!(instructions[0], "r".to_string());
        assert_eq!(instructions[1], "rg".to_string());
        assert_eq!(instructions[2], "rgb".to_string());
        assert_eq!(instructions[3], "rgbr".to_string());
        assert_eq!(instructions[4], "rgbrg".to_string());

        // vrv
        let instructions = to_instructions("vrv");
        assert_eq!(instructions[0], "v".to_string());
        assert_eq!(instructions[1], "vr".to_string());
    }

    //#[test]
    //fn test_part_2() {
    //    // TODO: 
    //    assert_eq!(part_1(TEST_INPUT), 0);
    //}
}
