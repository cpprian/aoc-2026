use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};

const K: u32 = 3;

#[derive(Eq)]
struct Node<'a> {
    id: &'a str,
    count: u64,
}

impl Ord for Node<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count.cmp(&other.count)
    }
}

impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl PartialOrd for Node<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn count_id_occurences(input: &str) -> HashMap<&str, u64> {
    let mut counts: HashMap<&str, u64> = HashMap::new();
    for id in input.lines() {
        *counts.entry(id).or_default() += 1;
    }

    counts
}

// TODO: add generic function that return total from node or reverse<node>

pub fn part1(input: &str) -> u64 {
    let counts = count_id_occurences(input);

    let mut heap = BinaryHeap::<Node>::new();
    for (id, count) in counts {
        heap.push(Node { id, count });
    }

    let mut total = 1;
    for _ in 0..K {
        match heap.pop().unwrap().id.parse::<u64>() {
            Ok(common) => total *= common,
            Err(_) => panic!(),
        }
    }

    total
}

pub fn part2(input: &str) -> u64 {
    let counts = count_id_occurences(input);

    let mut heap = BinaryHeap::<Reverse<Node>>::new();
    for (id, count) in counts {
        heap.push(Reverse(Node { id, count }));
    }

    let mut total = 1;
    for _ in 0..K {
        match heap.pop().unwrap().0.id.parse::<u64>() {
            Ok(common) => total *= common,
            Err(_) => panic!(),
        }
    }

    total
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

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193_050);
    }
}
