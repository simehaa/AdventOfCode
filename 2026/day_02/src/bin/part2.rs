fn main() {
    let input = include_str!("../../input.txt");
    let output = part1(input);
    println!("{output}");
}

fn part1(input: &str) -> usize {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v']; // loops around, continuous boundary conditions
    let ideal_order = ['r', 'v', 'b', 'g', 'y', 'o']; // from red -> last (max) v -> last of the remaining (max) b, so essentially backwards

    let mut idx = 0; // current position in waypoints
    let mut travel = 0; // total length traveled after performing the instructions in input

    for op in ideal_order {
        // We do exactly as before, but with the additional condition that we must
        // do all instructions according to the ideal_order
        for c in input.trim().chars() {
            if c != op {
                continue;
            }
            // program step: walk around waypoints until NEXT occurence of c
            loop {
                travel += 1;
                idx = (idx + 1) % waypoints.len();
                if c == waypoints[idx] {
                    break;
                }
            }
        }
    }
    travel
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_example_input(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input), expected);
    }
}
