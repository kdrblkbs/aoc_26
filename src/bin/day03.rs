#[derive(Debug)]
struct Grid {
    max_x: usize,
    max_y: usize,
    elements: Vec<char>
}

impl Grid {
    fn new(input: &str) -> Self {
        let split : Vec<&str> = input.split_whitespace().collect();
        let max_y = split.len();
        let max_x = split[0].len();
        if max_x != max_y {
            panic!("faulty grid");
        }

        let mut elements : Vec<char> = Vec::new();
        for y in 0..max_y {
            let current = split[y];
            if max_x != current.len() {
                panic!("faulty grid");
            }
            let chars = current.chars();
            for c in chars {
                elements.push(c);
            }
        }

        Self {
            max_x,
            max_y,
            elements,
        }
    }
    
    fn get(&self, x: usize, y: usize) -> char {
        let index = x + y * self.max_y;
        self.elements[index]
    }
}

fn get_next_trees(x_start: usize, y: usize, grid: &Grid) -> Vec<(usize, usize)> {
    let mut trees = Vec::new();
    for x in x_start..grid.max_x {
        if grid.get(x, y) == '#' {
            trees.push((x, y));
        }
    }
    trees
}

fn check_if_is_tree(x_start: usize, x_end: usize, y_start: usize, grid: &Grid) -> bool {
    let distance = x_end - x_start;
    let y_end = y_start + distance;

    if y_end >= grid.max_y {
        return false;
    }

    grid.get(x_start, y_end) == '#' && grid.get(x_end, y_end) == '#'
}

fn part_1(input: &str) -> u64 {
    let grid = Grid::new(input);
    let mut tree_count = 0;
    for y in 0..grid.max_y {
        for x in 0..grid.max_x {
            let element = grid.get(x, y);
            if element == '.' {
                continue;
            }

            let next_tree_candidates = get_next_trees(x+1, y, &grid);
            if next_tree_candidates.is_empty() {
               continue;
            }

            for candidate in next_tree_candidates {
                if check_if_is_tree(x, candidate.0, y, &grid) {
                    tree_count += 1;
                }
            }
        }
    }
    tree_count
}

fn part_2(input: &str) -> u64 {
    0
}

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

    #[test]
    fn test_part_1() {
         let input = "#...#
 .....
 .....
 .....
 #...#";
         assert_eq!(part_1(input), 1);
         let input = ".#..#
 .....
 .....
 .#..#
 .....";
         assert_eq!(part_1(input), 1);
         let input = ".....
 .....
 .##..
 .##..
 .....";
         assert_eq!(part_1(input), 1);
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part_1(input), 1);
        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(part_1(input), 2);
        let input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(part_1(input), 2);
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(part_1(input), 2);
        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(part_1(input), 2);
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part_1(input), 5);
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(part_1(input), 30);
    }

    #[test]
    fn test_part_2() {

    }
}
