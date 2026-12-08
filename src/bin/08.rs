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

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        assert_eq!(result, None);
    }
}
