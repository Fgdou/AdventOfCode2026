use std::collections::HashMap;

use regex::Regex;
use vector2d::Vector2D;

advent_of_code::solution!(7);

type Input = Vec<PointRef>;

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
enum PointRef {
    Absolute(String, Vector2D<i64>),
    Relative(String, Vector2D<i64>, String),
    Between(String, String, String)
}

fn parse(input: &str) -> Input {
    let parse_absolute = Regex::new(r"^(?<from>\w*) is at (?<x>\d*),(?<y>\d*)").unwrap();
    let parse_relative = Regex::new(r"^(?<from>\w*) is (?<x>(\+|-)\d*),(?<y>(\+|-)\d*) from (?<to>\w*)$").unwrap();
    let parse_between = Regex::new(r"^(?<from>\w*) is between (?<a>\w*) and (?<b>\w*)").unwrap();

    input.trim()
        .lines()
        .map(|line| {
            if let Some(absolute) = parse_absolute.captures(line) {
                let from = &absolute["from"];
                let x = absolute["x"].parse().unwrap();
                let y = absolute["y"].parse().unwrap();
                PointRef::Absolute(from.to_string(), Vector2D::new(x, y))
            }
            else if let Some(relative) = parse_relative.captures(line) {
                let from = &relative["from"];
                let to = &relative["to"];
                let x = relative["x"].parse().unwrap();
                let y = relative["y"].parse().unwrap();
                PointRef::Relative(from.to_string(), Vector2D::new(x, y), to.to_string())
            } else if let Some(between) = parse_between.captures(line) {
                let from = &between["from"];
                let a = &between["a"];
                let b = &between["b"];
                PointRef::Between(from.to_string(), a.to_string(), b.to_string())
            } else {
                panic!()
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let input = parse(input);
    let input = transform_input(input);
    let point = search_point(&input, "SHOVEL");
    Some(format!("{},{}", point.x, point.y))
}

fn transform_input(input: Input) -> HashMap<String, PointRef> {
    input.into_iter()
        .fold(HashMap::new(), |mut hashmap, i| {
            let from = match &i {
                PointRef::Absolute(from, _) => from,
                PointRef::Relative(from, _, _) => from,
                PointRef::Between(from, _, _) => from,
            };
            hashmap.insert(from.clone(), i);
            hashmap
        })
}

fn search_point(input: &HashMap<String, PointRef>, name: &str) -> Vector2D<i64> {
    match input.get(name).unwrap() {
        PointRef::Absolute(_, pos) => pos.clone(),
        PointRef::Relative(_, diff, to) => &search_point(input, to) + diff,
        PointRef::Between(_, a, b) => (search_point(input, a) + search_point(input, b))/2,
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
