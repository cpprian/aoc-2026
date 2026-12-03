const ROW: usize = 6;
const COL: usize = 6;
const MAX_STEP: usize = 6;

enum State {
    R,
    O,
    Y,
    G,
    B,
    V,
}

pub fn part1(input: &str) -> u64 {
    let prev_state = State::R;
    let curr_state = State::R;
    let total = 0;

    let mut mstate = [[0_usize; ROW]; COL];
    mstate[0][0] = MAX_STEP;

    for c in 1..COL {
        mstate[0][c] = c;
    }
    for r in 1..ROW {
        for c in 0..COL {
            if r.eq(&c) {
                mstate[r][c] = MAX_STEP;
            } else {
                mstate[r][c] = mstate[r - 1][c] - 1;
            }
        }
    }

    println!("mstate: {mstate:#?}");

    for state in input.chars() {}

    total
}

pub fn part2(input: &str) -> u64 {
    todo!()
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
        assert_eq!(part2(EXAMPLE3), 35);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(EXAMPLE), 193_050);
    // }
}
