fn main() {
    let input = include_str!("../../input.txt");
    let output = part1(input);
    println!("{output}");
}

fn part1(input: &str) -> usize {
    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in input.lines() {
        grid.push(line.trim().chars().collect());
    }
    let width = grid.len();
    let mut count = 0;

    for y in 0..width - 1 {
        for x in 0..width - 1 {
            // consider a square, this might be the top left corner of a square
            if grid[y][x] == '.' {
                continue;
            }
            // We now know for certain top left is a tree ('#')
            // Next: find the possible top right corners
            for x2 in x + 1..width {
                if grid[y][x2] == '.' {
                    continue;
                }
                // We now know top right corner is a tree ('#')
                let y2 = y + (x2 - x);
                // Just check, avoid large squares at bottom, that would go out of bounds
                if y2 >= width {
                    continue;
                }
                // check bottom left and bottom right
                if grid[y2][x] == '#' && grid[y2][x2] == '#' {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "#...#
        .....
        .....
        .....
        #...#",
        1
    )]
    #[case(
        ".#..#
        .....
        .....
        .#..#
        .....",
        1
    )]
    #[case(
        ".....
        .....
        .##..
        .##..
        .....",
        1
    )]
    #[case(
        "#.###
        .##.#
        ##.##
        .#.#.
        .##.#",
        1
    )]
    #[case(
        "#..#
        .##.
        .##.
        #..#",
        2
    )]
    #[case(
        "#...#
        .....
        ..#.#
        .....
        #.#.#",
        2
    )]
    #[case(
        "#...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#",
        2
    )]
    #[case(
        ".##..
        .##.#
        .....
        #.##.
        ..##.",
        2
    )]
    #[case(
        "#.#.#
        .....
        #.#.#
        .....
        #.#.#",
        5
    )]
    #[case(
        "#####
        #####
        #####
        #####
        #####",
        30
    )]
    fn test_example_input(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input), expected);
    }
}
