use std::collections::{HashMap, HashSet};

advent_of_code::solution!(6);

fn build_grid(mut input: Input) -> HashMap<(usize, usize), u64> {
    let size = input.len().isqrt();

    let mut table: HashMap<(usize, usize), u64> = Default::default();

    for y in 0..size {
        for x in 0..size {
            let mut count = 4;

            if x == 0 || x == size-1 {
                count -= 1;
            }
            if y == 0 || y == size-1 {
                count -= 1;
            }

            let a = if y > 0 {
                Some(*table.get(&(x, y-1)).unwrap())
            } else {
                None
            };
            let b = if x > 0 {
                Some(*table.get(&(x-1, y)).unwrap())
            } else {
                None
            };
            let should_countain = vec!(a,b).into_iter().filter_map(|c| c).collect();
            let n = take_next_number(&should_countain, count, &mut input);
            table.insert((x,y), n);
        }
    }

    table
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse(input);

    let grid = build_grid(input);
    let size = grid.len().isqrt();

    let middle = *grid.get(&(size/2, size/2)).unwrap();
    Some(middle)
}

fn take_next_number(should_contain: &HashSet<u64>, count: usize, input: &mut HashMap<u64, HashSet<u64>>) -> u64 {
    let n = *input.iter()
        .filter(|(_, v)| v.len() == count)
        .filter(|(_, v)| should_contain.iter().all(|s| v.contains(s)))
        .next()
        .unwrap()
        .0;
    input.remove(&n);
    n
}

pub fn part_two(input: &str) -> Option<String> {
    let input = parse(input);
    let size = input.len().isqrt();
    let grid = build_grid(input);

    let mut grid: HashMap<u64, (usize, usize)> = grid.into_iter().map(|(k, v)| (v, k)).fold(HashMap::new(), |mut hash, (k, v)| {
        hash.insert(k, v);
        hash
    });

    let is_example = size == 3;

    let coordinates = if is_example {
        vec!((11, 20), (10, 22), (12, 20))
    } else {
        vec!((47, 30), (29, 59), (56, 35))
    };

    let id_verify = if is_example {
        7
    } else {
        2026
    };

    // rotate and move
    for rotation in 0..8 {
        match get_grid_transform(&grid, &coordinates) {
            None => (),
            Some(vec) => {
                transform(&mut grid, &vec);
                break;
            }
        }

        rotate(&mut grid);
        if rotation == 4 {
            swap_grid(&mut grid);
        }
    }


    let id_pos = grid.get(&id_verify).unwrap();
    let res = format!("{},{}", id_pos.0, id_pos.1);

    Some(res)
}

fn swap_grid(grid: &mut HashMap<u64, (usize, usize)>) {
    grid.iter_mut().for_each(|(_, pos)| {
        *pos = (pos.1, pos.0);
    });
}

fn transform(grid: &mut HashMap<u64, (usize, usize)>, vec: &(usize, usize)) {
    grid.iter_mut().for_each(|(_, pos)| {
        pos.0 += vec.0;
        pos.1 += vec.1;
    })
}

fn get_grid_transform(grid: &HashMap<u64, (usize, usize)>, coordinates: &[(usize, usize)]) -> Option<(usize, usize)> {
    let vecs: HashSet<Option<(usize, usize)>> = coordinates.iter()
        .enumerate()
        .map(|(n, pos)| {
            let n = n+1;
            let grid_pos = grid.get(&(n as u64)).unwrap();

            let diff = (pos.0.checked_sub(grid_pos.0)?, pos.1.checked_sub(grid_pos.1)?);
            Some(diff)
        }).collect();

    if vecs.len() == 1 {
        vecs.into_iter().next().unwrap()
    } else {
        None
    }
}

type Input = HashMap<u64, HashSet<u64>>;

fn rotate(grid: &mut HashMap<u64, (usize, usize)>) {
    let size = grid.len().isqrt() as i64;

    grid.iter_mut().for_each(|(_, (x, y))| {
        let (x2, y2) = (*x as i64 - size/2, *y as i64 - size/2);
        let (x2, y2) = (y2, -x2);
        (*x, *y) = ((x2+size/2) as usize, (y2+size/2) as usize);
    })
}

fn parse(input: &str) -> Input {
    input.trim()
        .split('\n')
        .map(|line| {
            let mut iter = line.trim().split('-');
            let n = iter.next().unwrap().parse().unwrap();
            let v = iter.next().unwrap().split(',').map(|n| n.parse().unwrap()).collect::<HashSet<u64>>();

            (n, v)
        })
        .fold(HashMap::new(), |mut hash, (n, v)| {
            hash.entry(n).or_default().extend(&v);
            for vv in v {
                hash.entry(vv).or_default().insert(n);
            }
            hash
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,22".to_string()));
    }

    #[test]
    fn test_parse() {
        assert_eq!(vec!(
            (1, vec!(2, 3).into_iter().collect()),
            (2, vec!(1).into_iter().collect()),
            (3, vec!(1).into_iter().collect()),
        ).into_iter().fold(HashMap::new(), |mut hash, (k, v)| {
            hash.insert(k, v);
            hash
        }), parse("1-2,3"))
    }
}
