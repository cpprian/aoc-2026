use std::collections::HashMap;

pub fn part1(input: &str) -> u64 {
    let ids: Vec<&str> = input.lines().collect();

    let mut counts: HashMap<&str, u64> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }

    for (id, count) in counts {
        println!("{id}={count}");
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186_276);
    }
}
