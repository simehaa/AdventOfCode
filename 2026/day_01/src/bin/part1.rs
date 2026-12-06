use std::collections::HashMap;

fn main() {
    let input = include_str!("../../input.txt");
    let output = part1(input);
    println!("{output}");
}

fn part1(input: &str) -> usize {
    // Count the occurence of each number in the input
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for line in input.lines() {
        let count = counts
            .entry(line.parse::<usize>().expect("must be a number"))
            .or_insert(0);
        *count += 1;
    }

    // First we sort the counts, and only consider the top 3
    let mut top_n_keys: Vec<usize> = counts.values().copied().collect();
    top_n_keys.sort();
    let only_top_n = &top_n_keys[top_n_keys.len() - 3..];

    // Loop over HashMap and find the numbers with counts that are in only_top_n
    let mut res = 1;
    for (key, value) in counts {
        if only_top_n.contains(&value) {
            res *= key;
        }
    }
    res
}

// 1st: 568214922 too low
// 2nd: 489003075 too low
// 3rd: 609261609 correct

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_input() {
        let example_input = include_str!("../../example.txt");
        let result = part1(example_input);
        assert_eq!(result, 186276)
    }
}
