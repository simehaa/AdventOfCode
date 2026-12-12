fn main() {
    let barcode = include_str!("../../input.txt");
    let cleaned: String = barcode
        .trim()
        .chars()
        .filter(|&c| c != '\n' && c != '\r')
        .collect();
    let output = part2(&cleaned).unwrap().len();
    println!("{output}");
}

fn part2(barcode: &str) -> Option<Vec<u8>> {
    'next_len: for len in 1..=barcode.len() {
        // Attempt instruction of given length
        // Ex. let's say L=4
        // [****] must be repeated to satisy "r??br??b"
        // You might see here in this example that anything like [r**b] will satisfy the barcode
        // Algorithm:
        // 1) We will loop over the barcode, zipped with the repeating instruction cycled.
        // 2) Then we start adding constraints based on the color we observe in the barcode.
        // 3) If we meet a conflict, then an instruction of this len cannot satisfy the barcode
        // 4) If no conflicts was found through the entire barcode, this instruction is the solution
        let mut inst = vec![b'?'; len];
        let mut idx = 0;
        for c in barcode.bytes() {
            if c != b'?' {
                // This is the constraint conflict:
                // 1) inst already has a color constraint, AND
                // 2) the new color constraint (c) is different
                if inst[idx] != b'?' && inst[idx] != c {
                    continue 'next_len;
                }
                inst[idx] = c;
            }

            // loop the idx (repeats along barcode this way)
            idx += 1;
            if idx == len {
                idx = 0;
            }
        }
        // If the loop above runs to completion, that means no conflicts
        // triggered the continue (to top-level loop), so an instruction of this length
        // satisfies the barcode, return here
        return Some(inst);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part2() {
        let example = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let answer = "rrovbrgogryybvro";
        let output = part2(example).unwrap(); // "rrovbrgog?yy?vro"
        let answer_len = answer.chars().count();
        let output_len = output.len();
        assert_eq!(output_len, answer_len);
    }
}
