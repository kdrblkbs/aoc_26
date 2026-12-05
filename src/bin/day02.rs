use std::collections::HashMap;

fn part_1(program: &str) -> u64 {
    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut steps = 0;
    let mut index = 0usize;
    for waypoint in program.chars() {
        let mut temp_steps = 0;
        loop {
            index = (index + 1) % waypoints.len();
            temp_steps += 1;
            if waypoint == waypoints[index] {
                break;
            }
        }
        steps += temp_steps;
    }
    steps
}

fn find_max(current: char, chars: &HashMap<char, usize>) -> char {
    if current == 'r' {
        if chars.contains_key(&'r') {
            return 'r';
        }
        if chars.contains_key(&'v') {
            return 'v';
        }
        if chars.contains_key(&'b') {
            return 'b';
        }
        if chars.contains_key(&'g') {
            return 'g';
        }
        if chars.contains_key(&'y') {
            return 'y';
        }
        if chars.contains_key(&'o') {
            return 'o';
        }
    }
    if current == 'o' {
        if chars.contains_key(&'o') {
            return 'o';
        }
        if chars.contains_key(&'r') {
            return 'r';
        }
        if chars.contains_key(&'v') {
            return 'v';
        }
        if chars.contains_key(&'b') {
            return 'b';
        }
        if chars.contains_key(&'g') {
            return 'g';
        }
        if chars.contains_key(&'y') {
            return 'y';
        }
    }
    if current == 'y' {
        if chars.contains_key(&'y') {
            return 'y';
        }
        if chars.contains_key(&'o') {
            return 'o';
        }
        if chars.contains_key(&'r') {
            return 'r';
        }
        if chars.contains_key(&'v') {
            return 'v';
        }
        if chars.contains_key(&'b') {
            return 'b';
        }
        if chars.contains_key(&'g') {
            return 'g';
        }
    }
    if current == 'g' {
        if chars.contains_key(&'g') {
            return 'g';
        }
        if chars.contains_key(&'y') {
            return 'y';
        }
        if chars.contains_key(&'o') {
            return 'o';
        }
        if chars.contains_key(&'r') {
            return 'r';
        }
        if chars.contains_key(&'v') {
            return 'v';
        }
        if chars.contains_key(&'b') {
            return 'b';
        }
    }
    if current == 'b' {
        if chars.contains_key(&'b') {
            return 'b';
        }
        if chars.contains_key(&'g') {
            return 'g';
        }
        if chars.contains_key(&'y') {
            return 'y';
        }
        if chars.contains_key(&'o') {
            return 'o';
        }
        if chars.contains_key(&'r') {
            return 'r';
        }
        if chars.contains_key(&'v') {
            return 'v';
        }
    }
    //red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
    if current == 'v' {
        if chars.contains_key(&'v') {
            return 'v';
        }
        if chars.contains_key(&'b') {
            return 'b';
        }
        if chars.contains_key(&'g') {
            return 'g';
        }
        if chars.contains_key(&'y') {
            return 'y';
        }
        if chars.contains_key(&'o') {
            return 'o';
        }
        if chars.contains_key(&'r') {
            return 'r';
        }
    }
    panic!("we should never end up here");
}

fn rearrange_program(program: &str) -> String {
    let mut chars: HashMap<char, usize> = HashMap::new();
    for c in program.chars() {
        *chars.entry(c).or_insert(0) += 1
    }

    let mut current = 'r';
    let mut new_program = String::new();
    for _ in 0..program.len() {
        let max = find_max(current, &chars);
        let count = chars[&max];
        if count > 1 {
            chars.entry(max).and_modify(|e| *e -= 1);
        } else if count == 1 {
            chars.remove(&max);
        } else {
            panic!("count {count} can never occur");
        }
        current = max;
        new_program.push(max);
    }
    new_program
}

fn part_2(program: &str) -> u64 {
    let new_program = rearrange_program(program);
    part_1(&new_program)
}

fn main() {
    let input = std::fs::read_to_string("inputs/day02").expect("to read input");
    let input = input.trim();
    let result_part_1 = part_1(input);
    println!("result part 1: {result_part_1}");
    let result_part_2 = part_2(input);
    println!("result part 2: {result_part_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("obbvb"), 16);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
        // part 2
        assert_eq!(part_1("rrbbyy"), 32);
        assert_eq!(part_1("rvvvbg"), 33);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("rybryb"), 32); //rrbbyy
        assert_eq!(part_2("vrvbvg"), 33); //rvvvbg
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_part_2_find_max() {
        let chars = HashMap::from([('y', 2), ('b', 2), ('r', 2)]);
        assert_eq!(find_max('r', &chars), 'r');
        let chars = HashMap::from([('y', 2), ('b', 2), ('r', 1)]);
        assert_eq!(find_max('r', &chars), 'r');
        let chars = HashMap::from([('y', 2), ('b', 2)]);
        assert_eq!(find_max('r', &chars), 'b');
        let chars = HashMap::from([('y', 2), ('b', 1)]);
        assert_eq!(find_max('b', &chars), 'b');
        let chars = HashMap::from([('y', 2)]);
        assert_eq!(find_max('b', &chars), 'y');
        let chars = HashMap::from([('y', 1)]);
        assert_eq!(find_max('b', &chars), 'y');
    }

    #[test]
    fn test_part_2_rearrange() {
        assert_eq!(rearrange_program("rybryb"), "rrbbyy".to_string());
        assert_eq!(rearrange_program("vrvbvg"), "rvvvbg".to_string());
    }
}
