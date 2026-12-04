advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let input: Vec<Vec<char>> = parse(input);
    let instructions: Vec<Vec<char>> = input.iter().map(|i| find_smallest_instruction(i).iter().cloned().collect()).collect();
    let res = calculate_cost(&instructions);
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input: Vec<char> = parse(input).into_iter().flatten().collect();
    let instruction = find_smallest_instruction(&input);
    Some(instruction.len() as u64)
}

fn find_smallest_instruction(input: &[char]) -> &[char] {
    'l: for i in 1..input.len() {
        let mut possible: Vec<char> = input[0..i].iter().cloned().collect();
        for j in i..input.len() {
            match (possible[j%i], input[j]) {
                (_, '?') => (),
                ('?', c) => {
                    possible[j%i] = c;
                },
                (c1, c2) if c1 == c2 => (),
                _ => {
                    continue 'l;
                }
            }
        }
        return &input[0..i]
    }
    return input
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input.trim()
        .split('\n')
        .map(|line| line.trim().chars().collect())
        .collect()
}

fn calculate_cost(instructions: &Vec<Vec<char>>) -> u64 {
    instructions.iter()
        .map(|i| i.len() as u64)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_find_smallest() {
        let str: Vec<char> = "rgbrgbrgbr".chars().collect();
        assert_eq!(&str[0..3], find_smallest_instruction(&str));

        let str: Vec<char> = "?rv".chars().collect();
        assert_eq!(&str[0..2], find_smallest_instruction(&str));

        let str: Vec<char> = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".chars().collect();
        assert_eq!(&str[0..16], find_smallest_instruction(&str));
    }
}
