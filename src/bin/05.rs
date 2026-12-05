use std::collections::HashSet;

advent_of_code::solution!(5);

#[derive(Debug, Hash, PartialEq, Eq)]
enum Operation {
    Number(u8),
    Multiply(u8),
    Divide(u8),
    Switch(char, char),
    Octal,
    RemoveRight,
}

type Input = HashSet<Operation>;

pub fn part_one(input: &str) -> Option<u64> {
    // parse
    let input = parse(input);

    // calculate
    let mut numbers: HashSet<u64> = vec!(0).into_iter().collect();

    for _ in 0..3 {
        let mut new_numbers = HashSet::new();

        for operation in &input {
            for n in &numbers {
                new_numbers.insert(calc(*n, operation));
            }
        }

        numbers.extend(new_numbers);
    }

    // sum
    let res = numbers.into_iter().sum();

    Some(res)
}

fn switch(n: u64, n1: char, n2: char) -> u64 {
    let n = n.to_string();
    let n2 = n2.to_string();
    let n1 = n1.to_string();
    n.replace(&n1, &n2).parse().unwrap()
}

fn octal(n: u64) -> u64 {
    format!("{:o}", n).parse().unwrap()
}

fn calc(n: u64, operation: &Operation) -> u64 {
    match operation {
        Operation::Number(n2) => n*10 + *n2 as u64,
        Operation::Divide(n2) => n / *n2 as u64,
        Operation::Multiply(n2) => n * *n2 as u64,
        Operation::Switch(n1, n2) => switch(n, *n1, *n2),
        Operation::Octal => octal(n),
        Operation::RemoveRight => n/10,
    }
}

fn parse(input: &str) -> Input {
    let operations_str = input.trim().split_whitespace();

    operations_str.into_iter()
        .map(|s| &s[1..s.len()-1])
        .map(|s| {
            if s.len() == 1 {
                Operation::Number(s.parse().unwrap())
            } else if s == "oct" {
                Operation::Octal
            } else if s == "bksp" {
                Operation::RemoveRight
            } else if s.len() == 2 && s.chars().nth(0).unwrap() == '*' {
                Operation::Multiply(s.chars().nth(1).unwrap().to_string().parse().unwrap())
            } else if s.len() == 2 && s.chars().nth(0).unwrap() == '/' {
                Operation::Divide(s.chars().nth(1).unwrap().to_string().parse().unwrap())
            } else {
                Operation::Switch(s.chars().nth(0).unwrap(), s.chars().nth(3).unwrap())
            }
        })
        .collect()
}

pub fn part_two(input: &str) -> Option<u64> {
    // parse
    let input = parse(input);

    // calculate
    let mut numbers: HashSet<u64> = vec!(0).into_iter().collect();
    let mut last_size = 0;

    loop {
        let mut new_numbers = HashSet::new();

        for operation in &input {
            for n in &numbers {
                let res = calc(*n, operation);
                if res < 10000 {
                    new_numbers.insert(res);
                }
            }
        }

        numbers.extend(new_numbers);
        if last_size == numbers.len() {
            break;
        }
        last_size = numbers.len();
    }

    // sum
    let res = numbers.into_iter().sum();

    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_calc() {
        assert_eq!(calc(26, &Operation::RemoveRight), 2);
        assert_eq!(calc(101, &Operation::Switch('1', '8')), 808);
        assert_eq!(calc(123, &&Operation::Octal), 173);
        assert_eq!(calc(173, &&Operation::Octal), 255);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
