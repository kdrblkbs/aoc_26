use std::collections::{HashMap, HashSet};

#[derive(Debug)]
struct Grid {
    max_x: usize,
    max_y: usize,
    grid: Vec<u64>,
}

impl Grid {
    fn new(len: usize) -> Self {
        Self {
            max_x: len,
            max_y: len,
            grid: vec![0u64; len * len],
        }
    }

    fn insert(&mut self, x: usize, y: usize, val: u64) {
        if x >= self.max_x || y >= self.max_y {
            panic!("{x} {y} out of bounds");
        }
        let index = y * self.max_y + x;
        self.grid[index] = val;
    }

    fn get(&self, x: usize, y: usize) -> u64 {
        if x >= self.max_x || y >= self.max_y {
            panic!("out of bounds");
        }
        let index = y * self.max_y + x;
        self.grid[index]
    }

    fn get_by_value(&self, val: u64) -> (usize, usize) {
        for y in 0..self.max_y {
            for x in 0..self.max_x {
                let v = self.get(x, y);
                if v == val {
                    // !
                    return (x, self.max_y - 1 - y);
                }
            }
        }
        panic!("not found")
    }
}

fn to_ids(l: &str) -> (u64, Vec<u64>) {
    let split: Vec<&str> = l.trim().split('-').collect();
    if split.len() != 2 {
        panic!("somethings very wrong");
    }
    let id = split[0].parse::<u64>().expect("to parse to u64");
    let other_ids: Vec<u64> = split[1]
        .split(",")
        .map(|n| n.parse::<u64>().expect("to parse to u64"))
        .collect();
    (id, other_ids)
}

fn to_id_to_neighbors(input: &str) -> HashMap<u64, HashSet<u64>> {
    let ids_to_other_ids: Vec<(u64, Vec<u64>)> = input.split_whitespace().map(to_ids).collect();

    let mut id_to_neighbors: HashMap<u64, HashSet<u64>> = HashMap::new();
    for (id, other_ids) in ids_to_other_ids {
        for neighbor in other_ids {
            id_to_neighbors.entry(id).or_default();
            id_to_neighbors.entry(neighbor).or_default();
            id_to_neighbors
                .entry(id)
                .and_modify(|h| _ = h.insert(neighbor));
            id_to_neighbors
                .entry(neighbor)
                .and_modify(|h| _ = h.insert(id));
        }
    }
    id_to_neighbors
}

fn build_grid(
    corner_id: u64,
    len: usize,
    id_to_neighbors: &mut HashMap<u64, HashSet<u64>>,
) -> Grid {
    let mut grid: Grid = Grid::new(len);
    grid.insert(0, 0, corner_id);

    for i in 0..len - 1 {
        let mut next = 0;
        let current = grid.get(i, 0);
        let neighbors = id_to_neighbors.get(&current).expect("to have neighbors");

        for n in neighbors {
            if current == *n {
                continue;
            }
            if i > 0 && grid.get(i - 1, 0) == *n {
                continue;
            }
            if id_to_neighbors[n].len() <= 3 {
                next = *n;
                break;
            }
        }

        if next != 0 {
            id_to_neighbors
                .entry(current)
                .and_modify(|h| _ = h.remove(&next));
            grid.insert(i + 1, 0, next);
        }
    }

    for y in 1..len {
        for x in 0..len {
            let mut next = 0;
            let current = grid.get(x, y - 1);
            let neighbors = id_to_neighbors.get(&current).expect("to get neighbors");
            for n in neighbors {
                if x > 0 && *n == grid.get(x - 1, y - 1) {
                    continue;
                }
                if (x + 1) < len && *n == grid.get(x + 1, y - 1) {
                    continue;
                }
                if y > 1 && *n == grid.get(x, y - 2) {
                    continue;
                }
                next = *n;
                break;
            }
            grid.insert(x, y, next);
        }
    }
    grid
}

fn part_1(input: &str) -> u64 {
    let mut id_to_neighbors = to_id_to_neighbors(input);
    let mut corner_ids: Vec<u64> = Vec::new();
    for (k, v) in &id_to_neighbors {
        if v.len() == 2 {
            corner_ids.push(*k);
        }
    }
    let len = id_to_neighbors.len().isqrt();
    let half = len.div_euclid(2);
    println!("{corner_ids:?} {len} {half}");

    let grid = build_grid(corner_ids[0], len, &mut id_to_neighbors);

    println!("####");
    for y in 0..len {
        for x in 0..len {
            let i = grid.get(x, y);
            print!(" {i} ");
        }
        println!()
    }

    grid.get(half, half)
}

fn part_2(
    input: &str,
    id_one: (usize, usize),
    id_two: (usize, usize),
    id_three: (usize, usize),
    target_id: u64,
) -> (u64, u64) {
    let mut id_to_neighbors = to_id_to_neighbors(input);
    let mut corner_ids: Vec<u64> = Vec::new();
    for (k, v) in &id_to_neighbors {
        if v.len() == 2 {
            corner_ids.push(*k);
        }
    }
    let len = id_to_neighbors.len().isqrt();
    println!("{corner_ids:?} {len}");

    let grid = build_grid(corner_ids[0], len, &mut id_to_neighbors);

    println!("####");
    for y in 0..len {
        for x in 0..len {
            let i = grid.get(x, y);
            print!(" {i} ");
        }
        println!()
    }

    let (x1, y1) = grid.get_by_value(1);
    let (tx1, ty1) = id_one;
    let (dx1, dy1) = (tx1 - x1, ty1 - y1);
    println!("1: actual({x1},{y1}) -> target({tx1},{ty1}) -> diff({dx1},{dy1})");
    let (x2, y2) = grid.get_by_value(2);
    let (tx2, ty2) = id_two;
    let (dx2, dy2) = (tx2 - x2, ty2 - y2);
    println!("2: actual({x2},{y2}) -> target({tx2},{ty2}) -> diff({dx2},{dy2})");
    let (x3, y3) = grid.get_by_value(3);
    let (tx3, ty3) = id_three;
    let (dx3, dy3) = (tx3 - x3, ty3 - y3);
    println!("2: actual({x3},{y3}) -> target({tx3},{ty3}) -> diff({dx3},{dy3})");

    if dx1 == dx2 && dx2 == dx3 && dy1 == dy2 && dy2 == dy3 {
        let (x, y) = grid.get_by_value(target_id);
        let result = ((x + dx1) as u64, (y + dy1) as u64);
        println!("looks good {result:?}");
        return result;
    }
    panic!("todo")
}

fn main() {
    let input = std::fs::read_to_string("inputs/day06").expect("to read input");
    let input = input.trim();
    let result_part_1 = part_1(input);
    println!("result part 1: {result_part_1}");
    let result_part_2 = part_2(input, (47, 30), (29, 59), (56, 35), 2026);
    println!("result part 2: {result_part_2:?}");
}
#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    //4--9--2
    //|  |  |
    //1--6--5
    //|  |  |
    //3--8--7

    #[test]
    fn test_to_ids() {
        assert_eq!(to_ids("6-9,8"), (6, vec![9, 8]));
        assert_eq!(to_ids("3-1"), (3, vec![1]));
        assert_eq!(to_ids("5-7,6,2"), (5, vec![7, 6, 2]));
        assert_eq!(to_ids("8-3"), (8, vec![3]));
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 6);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(
            part_2(TEST_INPUT, (11, 20), (10, 22), (12, 20), 7),
            (12, 22)
        );
    }
}
