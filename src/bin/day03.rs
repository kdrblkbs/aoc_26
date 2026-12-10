#[derive(Debug)]
struct Grid {
    max_x: usize,
    max_y: usize,
    elements: Vec<char>,
}

impl Grid {
    fn new(input: &str) -> Self {
        let split: Vec<&str> = input.split_whitespace().collect();
        let max_y = split.len();
        let max_x = split[0].len();
        if max_x != max_y {
            panic!("faulty grid");
        }

        let mut elements: Vec<char> = Vec::new();
        for current in split.iter().take(max_y) {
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

fn is_tree(grid: &Grid, x: usize, y: usize) -> bool {
    x < grid.max_x && y < grid.max_y && grid.get(x, y) == '#'
}

fn part_1(input: &str) -> u64 {
    let grid = Grid::new(input);
    let mut trees: Vec<(usize, usize)> = Vec::new();
    for y in 0..grid.max_y {
        for x in 0..grid.max_x {
            if grid.get(x, y) == '#' {
                trees.push((x, y));
            }
        }
    }

    let mut result_count = 0;
    for i in 0..trees.len() {
        let (x_current, y_current) = trees[i];
        for next in trees.iter().skip(i + 1) {
            let (x_next, y_next) = *next;
            if y_current != y_next {
                continue;
            }
            let distance = x_next - x_current;
            let y_new = y_current + distance;
            if y_new >= grid.max_y {
                continue;
            }
            let y_left = grid.get(x_current, y_new);
            let y_right = grid.get(x_next, y_new);
            if y_left == '#' && y_right == '#' {
                result_count += 1;
            }
        }
    }
    result_count
}

/// A *----* B
///   |    |
///   |    |
/// C *----* D
fn part_2(input: &str) -> u64 {
    let grid = Grid::new(input);
    let mut trees: Vec<(isize, isize)> = Vec::new();
    for y in 0..grid.max_y {
        for x in 0..grid.max_x {
            if grid.get(x, y) == '#' {
                trees.push((x as isize, y as isize));
            }
        }
    }

    let mut result_count = 0;
    for i in 0..trees.len() {
        let (a_x, a_y) = trees[i];
        for tree in trees.iter().skip(i + 1) {
            //for j in i + 1..trees.len() {
            let (b_x, b_y) = *tree;
            let (distance_x, distance_y) = (b_x - a_x, b_y - a_y);
            let (c_x, c_y) = (a_x - distance_y, a_y + distance_x);
            let (d_x, d_y) = (b_x - distance_y, b_y + distance_x);

            if is_tree(&grid, c_x as usize, c_y as usize)
                && is_tree(&grid, d_x as usize, d_y as usize)
            {
                result_count += 1;
            }
        }
    }
    result_count / 2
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
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part_2(input), 1);
        let input = ".#...
....#
.....
#....
...#.";
        assert_eq!(part_2(input), 1);
        let input = "..#..
.....
#...#
.....
..#..";
        assert_eq!(part_2(input), 1);
        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(part_2(input), 1);
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(part_2(input), 6);
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(part_2(input), 6);
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part_2(input), 5);
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part_2(input), 196);
    }
}
