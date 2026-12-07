use std::{collections::{HashMap, HashSet}, ops::{Div, Mul}};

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

type Matrice = Vec<(Vec<f64>, Vector2D<f64>)>;

pub fn part_two(input: &str) -> Option<String> {
    let input = parse(input);
    let keys: HashSet<String> = input.iter().map(|i| match i {
        PointRef::Absolute(from, _) => vec!(from),
        PointRef::Relative(from, _, to) => vec!(from, to),
        PointRef::Between(from, a, b) => vec!(from, a, b),
    }).flatten().cloned().collect();
    let keys: HashMap<String, usize> = keys.into_iter().enumerate().fold(HashMap::new(), |mut hashmap, (i, n)| {
        hashmap.insert(n, i);
        hashmap
    });

    let matrice: Matrice = generate_matrice(input, &keys);
    let matrice = solve_matrice(matrice);
    let res = find_variable(&matrice, *keys.get("X").unwrap());

    Some(format!("{},{}", res.x, res.y))
}

fn find_variable(matrice: &Matrice, key: usize) -> Vector2D<f64> {
    for line in matrice {
        if *line.0.get(key).unwrap() == 1.0 {
            return line.1;
        }
    }
    panic!();
}

fn solve_matrice(mut matrice: Matrice) -> Matrice {
    // up to down
    for i in 0..matrice.len() {
        let line = matrice[i].clone();
        let first_indice = line.0.iter().enumerate().find(|p| *p.1 != 0.0).unwrap().0;
        let divide_by = line.0[first_indice];

        matrice[i] = divide(&line, divide_by);
        let line = matrice[i].clone();

        for j in (i+1)..matrice.len() {
            let other_line = matrice[j].clone();
            let subsctract_by = other_line.0[first_indice];

            if subsctract_by != 0.0 {
                matrice[j] = substract(&other_line, &multiply(&line, subsctract_by));
            }
        }
    }

    // down to up
    for i in (0..matrice.len()).rev() {
        let line = matrice[i].clone();
        let first_indice = line.0.iter().enumerate().find(|p| *p.1 != 0.0).unwrap().0;

        for j in (0..i).rev() {
            let other_line = matrice[j].clone();
            let subsctract_by = other_line.0[first_indice];

            if subsctract_by != 0.0 {
                matrice[j] = substract(&other_line, &multiply(&line, subsctract_by));
            }
        }
    }

    matrice
}

fn multiply(line: &(Vec<f64>, Vector2D<f64>), by: f64) -> (Vec<f64>, Vector2D<f64>) {
    (
        line.0.iter().map(|n| n*by).collect(),
        line.1.mul(by)
    )
}

fn substract(line: &(Vec<f64>, Vector2D<f64>), subsctract_by: &(Vec<f64>, Vector2D<f64>)) -> (Vec<f64>, Vector2D<f64>) {
    (
        (0..line.0.len()).into_iter().map(|i| line.0[i] - subsctract_by.0[i]).collect(),
        line.1 - subsctract_by.1
    )
}

fn divide(line: &(Vec<f64>, Vector2D<f64>), divide_by: f64) -> (Vec<f64>, Vector2D<f64>) {
    (
        line.0.iter().map(|n| n/divide_by).collect(),
        line.1.div(divide_by)
    )
}

fn generate_matrice(input: Vec<PointRef>, keys: &HashMap<String, usize>) -> Matrice {
    input.into_iter().map(|equation| {
        let mut line: Vec<_> = (0..keys.len()).into_iter().map(|_| 0.0).collect();
        let mut end_of_line = Vector2D::new(0, 0);

        match equation {
            PointRef::Absolute(from, pos) => {
                line[*keys.get(&from).unwrap()] = 1.0;
                end_of_line = pos;
            },
            PointRef::Relative(from, diff, to) => {
                line[*keys.get(&from).unwrap()] = 1.0;
                line[*keys.get(&to).unwrap()] = -1.0;
                end_of_line = diff;
            },
            PointRef::Between(from, a, b) => {
                line[*keys.get(&from).unwrap()] = 2.0;
                line[*keys.get(&a).unwrap()] = -1.0;
                line[*keys.get(&b).unwrap()] = -1.0;
            },
        }

        (line, Vector2D::new(end_of_line.x as f64, end_of_line.y as f64))
    }).collect()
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
    fn test_matrice() {
        let matrice = vec!(
            (vec!(2.0, -1.0, -1.0), Vector2D::new(2.0, 2.0)),
            (vec!(1.0, 0.0, 0.0), Vector2D::new(1.0, 1.0)),
            (vec!(1.0, 1.0, 0.0), Vector2D::new(1.0, 1.0)),
        );

        let res = solve_matrice(matrice);

        print_matrice(&res);
    }

}
