use std::collections::HashMap;

advent_of_code::solution!(2);

const CHAR_MAPPING: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part_one(input: &str) -> Option<usize> {
    let mut cursor = 0usize;

    for c in input.trim().chars() {
        cursor += 1;

        while CHAR_MAPPING[cursor%6] != c {
            cursor += 1;
        }
    }

    Some(cursor)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.trim();

    println!("{}", input);

    // count
    let count = input.chars().fold(HashMap::<char, u64>::new(), |mut acc, e| {
        *acc.entry(e).or_default() += 1;
        acc
    });
    let mut count: Vec<(char, u64)> = count.into_iter().collect();

    // sort
    let mut count: Vec<(usize, u64)> = count.into_iter().map(|(e, n)| (CHAR_MAPPING.iter().position(|c| c == &e).unwrap(), n)).collect();
    count.sort_by_key(|(p, _)| if *p == 0 {7} else {*p});
    count.reverse();

    println!("{:?}", count);

    // calculate
    let mut distance: u64 = 0;

    for (pos, n) in count {
        let n = n-1;

        print!("{} from {} to ", pos, distance);
        distance += 1;
        while pos as u64 != distance%6 {
            distance += 1;
        }
        println!("{} final {}*6={}", distance, n, distance + n*6);

        distance += n*6


    }
    println!();
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
