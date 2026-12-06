use std::collections::HashMap;

fn main() {
    let input = include_str!("../../input.txt");
    let output = part2(input);
    println!("{output}");
}

fn part2(input: &str) -> usize {
    // Count the occurence of each number in the input
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for line in input.lines() {
        let count = counts
            .entry(line.parse::<usize>().expect("must be a number"))
            .or_insert(0);
        *count += 1;
    }

    // First we sort the counts, and this time we just pick the BOTTOM 3
    let mut top_n_keys: Vec<usize> = counts.values().copied().collect();
    top_n_keys.sort();
    let only_top_n = &top_n_keys[..3];

    // Loop over HashMap and find the numbers with counts that are in only_top_n
    let mut result = 1;
    for (key, value) in counts {
        if only_top_n.contains(&value) {
            result *= key;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_input() {
        let example_input = include_str!("../../example.txt");
        let result = part2(example_input);
        assert_eq!(result, 193050)
    }
}
