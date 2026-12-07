fn main() {
    let input = include_str!("../../input.txt");
    let output = part1(input);
    println!("{output}");
}

fn part1(input: &str) -> usize {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v']; // loops around, continuous boundary conditions
    let len = waypoints.len();

    // Dynamic variables
    let mut idx = 0; // current position in waypoints
    let mut travel = 0; // total length traveled after performing the instructions in input

    for c in input.trim().chars() {
        // program step: walk around waypoints until NEXT occurence of c
        loop {
            travel += 1;
            idx = (idx + 1) % len;
            if c == waypoints[idx] {
                break;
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
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_example_input(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input), expected);
    }
}
