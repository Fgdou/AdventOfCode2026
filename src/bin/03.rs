use std::{collections::HashSet, hash::Hash, ops::{Add, Sub}};

advent_of_code::solution!(3);

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn rotated_90(&self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }
}
impl Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    // get list of point
    let points: HashSet<Point> = input.trim()
        .split('\n')
        .into_iter()
        .enumerate()
        .map(|(y, line)| {
            line.trim()
                .chars()
                .into_iter()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(|(x, _)| Point{x: x as i64, y: y as i64})
                .collect::<HashSet<Point>>()
        })
        .flatten()
        .collect();

    // for each point, find 1 point on x, another on y, and the last one
    let mut count = 0;

    for point in &points {
        for second_point in &points {
            if point.x >= second_point.x || point.y != second_point.y {
                continue;
            }

            let diff = second_point.clone() - point.clone();

            let third_point_pos = second_point.clone() + diff.rotated_90();
            let fourth_point_pos = third_point_pos.clone() + diff.rotated_90().rotated_90();

            if points.contains(&third_point_pos) && points.contains(&fourth_point_pos) {
                count += 1;
            }
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Get all points
    let points: HashSet<Point> = input.trim()
        .split('\n')
        .into_iter()
        .enumerate()
        .map(|(y, line)| {
            line.trim()
                .chars()
                .into_iter()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(|(x, _)| Point{x: x as i64, y: y as i64})
                .collect::<Vec<Point>>()
        })
        .flatten()
        .collect();


    // For each on others with x1 > x2 and y1 >= y2
    let mut count = 0;
    for point in &points {
        for second_point in &points {
            if point.x >= second_point.x || point.y > second_point.y {
                continue;
            }


            let diff = second_point.clone() - point.clone();

            let third_point_pos = second_point.clone() + diff.rotated_90();
            let fourth_point_pos = third_point_pos.clone() + diff.rotated_90().rotated_90();

            if points.contains(&third_point_pos) && points.contains(&fourth_point_pos) {
                count += 1;
            }
        }
    }

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(&advent_of_code::template::read_file_part("examples", DAY, 1)), Some(1));
        assert_eq!(part_one(&advent_of_code::template::read_file_part("examples", DAY, 2)), Some(2));
        assert_eq!(part_one(&advent_of_code::template::read_file_part("examples", DAY, 30)), Some(30));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(&advent_of_code::template::read_file_part("examples", DAY, 21)), Some(1));
        assert_eq!(part_two(&advent_of_code::template::read_file_part("examples", DAY, 26)), Some(6));
        assert_eq!(part_two(&advent_of_code::template::read_file_part("examples", DAY, 25)), Some(5));
        assert_eq!(part_two(&advent_of_code::template::read_file_part("examples", DAY, 29)), Some(196));
    }
}
