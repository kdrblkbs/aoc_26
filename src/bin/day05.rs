use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Button {
    Append(u64),
    Mult(u64),
    Div(u64),
    Repl(u64, u64),
    Oct,
    Bksp,
}

impl Button {
    fn push(&self, current: u64) -> u64 {
        match self {
            Button::Append(a) => Self::append(current, *a),
            Button::Mult(m) => Self::mult(current, *m),
            Button::Div(d) => Self::div(current, *d),
            Button::Repl(f, t) => Self::repl(current, *f, *t),
            Button::Oct => Self::oct(current),
            Button::Bksp => Self::bksp(current),
        }
    }

    fn append(current: u64, append_value: u64) -> u64 {
        current * 10 + append_value
    }

    fn mult(current: u64, mult_value: u64) -> u64 {
        current * mult_value
    }

    fn div(current: u64, div_value: u64) -> u64 {
        current.div_euclid(div_value)
    }

    fn repl(current: u64, from: u64, to: u64) -> u64 {
        let from: char = from.to_string().chars().take(1).collect::<Vec<char>>()[0];
        let to: char = to.to_string().chars().take(1).collect::<Vec<char>>()[0];
        let temp: Vec<char> = current.to_string().chars().collect();
        let mut result = String::new();
        for item in temp {
            if item == from {
                result.push(to);
            } else {
                result.push(item);
            }
        }
        result.parse::<u64>().expect("to parse to u64")
    }

    fn oct(current: u64) -> u64 {
        format!("{current:o}")
            .parse::<u64>()
            .expect("to parse to u64")
    }

    fn bksp(current: u64) -> u64 {
        current.div_euclid(10)
    }
}

impl TryFrom<&str> for Button {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let stripped = value
            .strip_prefix('[')
            .ok_or(format!("{value} does not start with a ["))?
            .strip_suffix(']')
            .ok_or(format!("{value} does not end with a ]"))?;

        if stripped == "oct" {
            return Ok(Button::Oct);
        }

        if stripped == "bksp" {
            return Ok(Button::Bksp);
        }

        let chars: Vec<char> = stripped.chars().collect();
        if chars.len() == 1 {
            let num = chars[0].to_digit(10).ok_or("todo".to_string())?;
            return Ok(Button::Append(num as u64));
        }

        if chars.len() == 2 {
            let num = chars[1].to_digit(10).ok_or("todo".to_string())?;
            let op = chars[0];
            if op == '*' {
                return Ok(Button::Mult(num as u64));
            } else if op == '/' {
                return Ok(Button::Div(num as u64));
            } else {
                return Err("todo".to_string());
            }
        }

        if chars.len() == 4 {
            let from = chars[0].to_digit(10).ok_or("todo".to_string())?;
            let to = chars[3].to_digit(10).ok_or("todo".to_string())?;
            if chars[1] == '-' && chars[2] == '>' {
                return Ok(Button::Repl(from as u64, to as u64));
            }
        }

        Err("big time todo".to_string())
    }
}

fn to_buttons(input_buttons: &str) -> Vec<Button> {
    input_buttons
        .split_whitespace()
        .map(|b| Button::try_from(b).expect("to be a button"))
        .collect()
}

fn push_buttons(buttons: Vec<Button>) -> u64 {
    let mut result = 0;
    for button in buttons {
        result = button.push(result);
    }
    result
}

fn to_button_sequences(input_buttons: Vec<Button>) -> Vec<Vec<Button>> {
    let mut sequences = Vec::new();

    for button in &input_buttons {
        sequences.push(vec![*button]);
    }

    let length = input_buttons.len();

    for i in 0..length {
        for j in 0..length {
            sequences.push(vec![input_buttons[i], input_buttons[j]]);
        }
    }

    for i in 0..length {
        for j in 0..length {
            for k in 0..length {
                sequences.push(vec![input_buttons[i], input_buttons[j], input_buttons[k]]);
            }
        }
    }

    sequences
}

fn part_1(input_buttons: &str) -> u64 {
    let buttons = to_buttons(input_buttons);
    let button_sequences = to_button_sequences(buttons);
    let mut results: HashSet<u64> = HashSet::new();
    for sequence in button_sequences {
        let result = push_buttons(sequence);
        results.insert(result);
    }
    results.iter().sum()
}

fn part_2(input_buttons: &str) -> u64 {
    let buttons = to_buttons(input_buttons);
    let start = 0u64;

    let mut seen: HashSet<u64> = HashSet::from([start]);
    let mut stack: Vec<u64> = vec![start];

    while let Some(num) = stack.pop() {
        for button in &buttons {
            let new = button.push(num);
            if new <= 9999 && seen.insert(new) {
                stack.push(new);
            }
        }
    }

    seen.iter().sum()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day05").expect("to read input");
    let input = input.trim();
    let result_part_1 = part_1(input);
    println!("result part 1: {result_part_1}");
    let result_part_2 = part_2(input);
    println!("result part 2: {result_part_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_to_buttons() {
        let expected: Vec<Button> = vec![
            Button::Append(9),
            Button::Mult(9),
            Button::Div(2),
            Button::Repl(1, 9),
            Button::Oct,
            Button::Bksp,
        ];
        let actual = to_buttons(TEST_INPUT);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_push_button() {
        let append_9 = Button::Append(9);
        let mult_9 = Button::Mult(9);
        let div_2 = Button::Div(2);
        let repl_1_9 = Button::Repl(1, 9);
        let oct = Button::Oct;
        let bksp = Button::Bksp;

        assert_eq!(append_9.push(0), 9);
        assert_eq!(append_9.push(9), 99);
        assert_eq!(append_9.push(99), 999);

        assert_eq!(mult_9.push(0), 0);
        assert_eq!(mult_9.push(9), 81);
        assert_eq!(mult_9.push(81), 729);

        assert_eq!(append_9.push(0), 9);
        assert_eq!(mult_9.push(9), 81);
        assert_eq!(append_9.push(81), 819);

        assert_eq!(append_9.push(0), 9);
        assert_eq!(append_9.push(9), 99);
        assert_eq!(mult_9.push(99), 891);

        assert_eq!(div_2.push(0), 0);
        assert_eq!(div_2.push(9), 4);
        assert_eq!(div_2.push(4), 2);
        assert_eq!(div_2.push(99), 49);

        assert_eq!(append_9.push(0), 9);
        assert_eq!(div_2.push(9), 4);
        assert_eq!(mult_9.push(4), 36);

        assert_eq!(append_9.push(0), 9);
        assert_eq!(mult_9.push(9), 81);
        assert_eq!(div_2.push(81), 40);

        assert_eq!(repl_1_9.push(81), 89);

        assert_eq!(bksp.push(81), 8);
        assert_eq!(bksp.push(881), 88);
        assert_eq!(bksp.push(8), 0);

        assert_eq!(oct.push(9), 11);
        assert_eq!(oct.push(11), 13);
    }

    #[test]
    fn test_push_buttons() {
        let append_9 = Button::Append(9);
        let mult_9 = Button::Mult(9);
        let div_2 = Button::Div(2);
        let repl_1_9 = Button::Repl(1, 9);
        let oct = Button::Oct;
        let bksp = Button::Bksp;

        //0: (no buttons pushed)
        let buttons = vec![];
        assert_eq!(push_buttons(buttons), 0);
        //1: [9][oct][bksp]
        let buttons = vec![append_9, oct, bksp];
        assert_eq!(push_buttons(buttons), 1);
        //2: [9][/2][/2]
        let buttons = vec![append_9, div_2, div_2];
        assert_eq!(push_buttons(buttons), 2);
        //4: [9][/2]
        let buttons = vec![append_9, div_2];
        assert_eq!(push_buttons(buttons), 4);
        //5: [9][oct][/2]
        let buttons = vec![append_9, oct, div_2];
        assert_eq!(push_buttons(buttons), 5);
        //8: [9][*9][bksp]
        let buttons = vec![append_9, mult_9, bksp];
        assert_eq!(push_buttons(buttons), 8);
        //9: [9]
        let buttons = vec![append_9];
        assert_eq!(push_buttons(buttons), 9);
        //11: [9][oct]
        let buttons = vec![append_9, oct];
        assert_eq!(push_buttons(buttons), 11);
        //13: [9][oct][oct]
        let buttons = vec![append_9, oct, oct];
        assert_eq!(push_buttons(buttons), 13);
        //36: [9][/2][*9]
        let buttons = vec![append_9, div_2, mult_9];
        assert_eq!(push_buttons(buttons), 36);
        //40: [9][*9][/2]
        let buttons = vec![append_9, mult_9, div_2];
        assert_eq!(push_buttons(buttons), 40);
        //49: [9][9][/2]
        let buttons = vec![append_9, append_9, div_2];
        assert_eq!(push_buttons(buttons), 49);
        //81: [9][*9]
        let buttons = vec![append_9, mult_9];
        assert_eq!(push_buttons(buttons), 81);
        //89: [9][*9][1->9]
        let buttons = vec![append_9, mult_9, repl_1_9];
        assert_eq!(push_buttons(buttons), 89);
        //99: [9][9]
        let buttons = vec![append_9, append_9];
        assert_eq!(push_buttons(buttons), 99);
        //119: [9][oct][9]
        let buttons = vec![append_9, oct, append_9];
        assert_eq!(push_buttons(buttons), 119);
        //121: [9][*9][oct]
        let buttons = vec![append_9, mult_9, oct];
        assert_eq!(push_buttons(buttons), 121);
        //143: [9][9][oct]
        let buttons = vec![append_9, append_9, oct];
        assert_eq!(push_buttons(buttons), 143);
        //729: [9][*9][*9]
        let buttons = vec![append_9, mult_9, mult_9];
        assert_eq!(push_buttons(buttons), 729);
        //819: [9][*9][9]
        let buttons = vec![append_9, mult_9, append_9];
        assert_eq!(push_buttons(buttons), 819);
        //891: [9][9][*9]
        let buttons = vec![append_9, append_9, mult_9];
        assert_eq!(push_buttons(buttons), 891);
        //999: [9][9][9]
        let buttons = vec![append_9, append_9, append_9];
        assert_eq!(push_buttons(buttons), 999);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 4268);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 35332647);
    }
}
