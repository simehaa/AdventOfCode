use std::collections::VecDeque;

fn main() {
    let barcodes = include_str!("../../input.txt");
    let result = part1(barcodes);
    println!("{result}");
}

fn part1(barcodes: &str) -> usize {
    barcodes
        .lines()
        .map(|barcode| find_shortest_instruction(barcode).unwrap())
        .sum()
}

// Test to iterate the instruction throughout the barcode
// Returns true if all non-? characters match (on bytes)
fn check_instruction(barcode: &str, instruction: &str) -> bool {
    if instruction.is_empty() {
        return false;
    }
    barcode
        .bytes() // for all the characters (bytes) of the barcode
        .zip(instruction.bytes().cycle()) // zipped with instruction, which cycles/repeating
        .all(|(c, i)| c == b'?' || c == i) // we check all, accept only if either the barcode character is '?' otherwise must match instruction
}

fn find_shortest_instruction(barcode: &str) -> Option<usize> {
    let mut queue = VecDeque::from([String::new()]);
    while let Some(instruction) = queue.pop_front() {
        // Exit condition
        if check_instruction(barcode, &instruction) {
            return Some(instruction.chars().count());
        }

        let l = instruction.chars().count();
        let next_char: char = barcode.chars().nth(l).unwrap();
        for c in "roygbv".chars() {
            // If not ? -> then we know what next color is, so skip unless it is this
            if next_char != '?' && next_char != c {
                continue;
            }
            let mut new_instruction = String::with_capacity(l + 1);
            new_instruction.push_str(&instruction); // add the previous instruction
            new_instruction.push(c); // add the color to the end
            queue.push_back(new_instruction);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbrgb", "rgb", true)]
    #[case("rgb?", "rgb", true)]
    #[case("????", "r", true)]
    #[case("o??v???y", "ovyvo", true)]
    #[case("rgbr", "rg", false)]
    fn test_check_instruction(
        #[case] barcode: &str,
        #[case] instruction: &str,
        #[case] expected: bool,
    ) {
        assert_eq!(check_instruction(barcode, instruction), expected);
    }

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_example_input(#[case] barcode: &str, #[case] expected: usize) {
        assert_eq!(find_shortest_instruction(barcode).unwrap(), expected);
    }

    #[test]
    fn test_part1() {
        let barcodes: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(barcodes), 16);
    }
}
