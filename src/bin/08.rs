advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let input = parse(input);

    let minimum_size = input.start + input.length;
    let hash: String = generate_hash(&input.seed, minimum_size);
    let password = &hash[input.start-1..input.start-1+input.length];
    Some(password.to_string())
}

fn generate_hash(seed: &str, minimum_size: usize) -> String {
    let mut generated = seed.to_string();
    let mut n = 0;
    while generated.len() < minimum_size {
        let slice = &generated[(n)..(n+1+n)].to_string();
        let new = generated + &slice.chars().rev().collect::<String>();
        generated = new;

        n += 1;
    }
    generated
}

pub fn part_two(input: &str) -> Option<String> {
    let mut input = parse(input);
    input.start += 100000000000000;

    let hash = (input.start-1..input.start-1+input.length).into_iter().map(|i| find_letter_hash(&input.seed, i)).collect();

    Some(hash)
}

#[derive(Debug, PartialEq)]
struct SliceInfo {
    start: usize,
    length: usize,
    char_pos: usize,
}
fn find_slice_number(n: usize) -> SliceInfo {
    let mut calc = 1;
    let mut count = 1;
    while calc <= n {
        count += 1;
        calc += count;
    }

    SliceInfo{
        length: count,
        start: calc-count,
        char_pos: n-(calc-count),
    }
}

fn find_letter_hash(seed: &str, i: usize) -> char {
    if let Some(c) = seed.chars().nth(i) {
        c
    } else {
        let slice_pos = find_slice_number(i-seed.len());
        let pos_reversed = slice_pos.length+slice_pos.length-slice_pos.char_pos-2;
        find_letter_hash(seed, pos_reversed)
    }
}

struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Input {
    let mut it = input.trim().lines();
    let seed = it.next().unwrap().strip_prefix("Seed: ").unwrap().to_string();
    let start = it.next().unwrap().strip_prefix("Password start: ").unwrap().parse().unwrap();
    let length = it.next().unwrap().strip_prefix("Password length: ").unwrap().parse().unwrap();

    Input {
        seed,
        start,
        length,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }

    #[test]
    fn test_slice() {
        assert_eq!(SliceInfo{length: 1, start: 0, char_pos: 0}, find_slice_number(4-4));
        assert_eq!(SliceInfo{length: 2, start: 1, char_pos: 0}, find_slice_number(5-4));
        assert_eq!(SliceInfo{length: 2, start: 1, char_pos: 1}, find_slice_number(6-4));
        assert_eq!(SliceInfo{length: 3, start: 3, char_pos: 0}, find_slice_number(7-4));
        assert_eq!(SliceInfo{length: 3, start: 3, char_pos: 1}, find_slice_number(8-4));
        assert_eq!(SliceInfo{length: 3, start: 3, char_pos: 2}, find_slice_number(9-4));
        assert_eq!(SliceInfo{length: 4, start: 6, char_pos: 0}, find_slice_number(10-4));
        assert_eq!(SliceInfo{length: 4, start: 6, char_pos: 1}, find_slice_number(11-4));
        assert_eq!(SliceInfo{length: 4, start: 6, char_pos: 2}, find_slice_number(12-4));
        assert_eq!(SliceInfo{length: 4, start: 6, char_pos: 3}, find_slice_number(13-4));
    }

    #[test]
    fn test_find_letter_hash() {
        let seed = "abcde";
        let expected = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";

        for (i, c) in expected.chars().enumerate() {
            println!("{}", i);
            assert_eq!(c, find_letter_hash(seed, i), "{}", i);
        }
    }
}
