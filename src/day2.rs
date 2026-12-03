use std::array;

const ROW: usize = 6;
const COL: usize = 6;
const MAX_STEP: usize = 6;

#[repr(usize)]
#[derive(Copy, Clone, Debug)]
enum State {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl State {
    fn map_str_to_state(state: char) -> State {
        match state {
            'r' => State::R,
            'o' => State::O,
            'y' => State::Y,
            'g' => State::G,
            'b' => State::B,
            'v' => State::V,
            _ => {
                println!("something: {state}");
                panic!();
            }
        }
    }
}

fn load_possible_states() -> [[u64; COL]; ROW] {
    array::from_fn(|r| array::from_fn(|c| ((c + MAX_STEP - r - 1) % MAX_STEP + 1) as u64))
}

pub fn part1(input: &str) -> u64 {
    let mut prev_state = State::R;
    let mut curr_state = State::R;
    let mut total: u64 = 0;

    let mut mstate = load_possible_states();

    for state in input.chars() {
        curr_state = State::map_str_to_state(state);

        total += mstate[prev_state as usize][curr_state as usize];

        prev_state = curr_state;
    }

    total
}

pub fn part2(input: &str) -> u64 {
    let mut total: u64 = 0;
    let mut mstate = load_possible_states();

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "roygbv";
    const EXAMPLE2: &str = "vbgyor";
    const EXAMPLE3: &str = "vvvvvv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), 11);
        assert_eq!(part1(EXAMPLE2), 30);
        assert_eq!(part1(EXAMPLE3), 35);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(EXAMPLE), 193_050);
    // }
}
