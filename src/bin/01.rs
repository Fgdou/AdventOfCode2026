use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let numbers: Vec<u64> = input.split('\n')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();

    let count: HashMap<u64, u64> = numbers.into_iter()
        .fold(HashMap::new(), |mut acc, e| {
            *acc.entry(e).or_default() += 1;
            acc
        });

    let mut top: Vec<(u64, u64)> = count.into_iter()
        .collect();

    top.sort_by_key(|e| e.1);
    top.reverse();

    let top3 = &top[0..3];

    let multiply = top3.iter().map(|e| e.0).reduce(|a, b| a * b).unwrap();

    Some(multiply)
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers: Vec<u64> = input.split('\n')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();

    let count: HashMap<u64, u64> = numbers.into_iter()
        .fold(HashMap::new(), |mut acc, e| {
            *acc.entry(e).or_default() += 1;
            acc
        });

    let mut top: Vec<(u64, u64)> = count.into_iter()
        .collect();

    top.sort_by_key(|e| e.1);

    let top3 = &top[0..3];

    let multiply = top3.iter().map(|e| e.0).reduce(|a, b| a * b).unwrap();

    Some(multiply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
