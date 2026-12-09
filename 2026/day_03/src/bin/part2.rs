fn main() {
    let input = include_str!("../../input.txt");
    let output = part1(input);
    println!("{output}");
}

// Out of bounds
fn oob(x: i32, width: i32) -> bool {
    if (x < 0) | (x >= width) {
        return true;
    }
    false
}

// just fetch the character, but must cast y and x to uszie first
fn elem(grid: &Vec<Vec<char>>, y: i32, x: i32) -> char {
    grid[y as usize][x as usize]
}

fn part1(input: &str) -> usize {
    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in input.lines() {
        grid.push(line.trim().chars().collect());
    }
    let w = grid.len() as i32;
    let mut count = 0;

    for y in 0..w - 1 {
        for x in 0..w - 1 {
            // consider a square, this might be the top left corner of a square
            if elem(&grid, y, x) == '.' {
                continue;
            }
            // We now know for certain top left is a tree ('#')
            // Next: find the possible top right corners
            // and we allow y2 to be at or lower than top left corner
            for y2 in y..w {
                for x2 in x + 1..w {
                    if elem(&grid, y2, x2) == '.' {
                        continue;
                    }
                    // We now know top right corner is a tree ('#')
                    // Next part is tricky,
                    // 1) determine the location of the two other potential corners by parametrization
                    // 2) check that everything is in-bounds
                    // 3) check if the other two corners are trees
                    // .#... y,x = 0,1
                    // ....# y2,x2 = 1,4 --> dy,dx = 1,3
                    // .....
                    // #.... y3,x3 = 3,0 = y+dx,x-dy
                    // ...#. y4,x4 = 4,3 = y2+dx,x2-dy
                    let dy = y2 - y;
                    let dx = x2 - x;
                    let y3 = y + dx;
                    let x3 = x - dy;
                    let y4 = y2 + dx;
                    let x4 = x2 - dy;
                    if oob(y3, w) || oob(x3, w) || oob(y4, w) || oob(x4, w) {
                        continue;
                    }
                    // check bottom left and bottom right
                    if elem(&grid, y3, x3) == '#' && elem(&grid, y4, x4) == '#' {
                        count += 1;
                    }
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
        ".#...
        ....#
        .....
        #....
        ...#.",
        1
    )]
    #[case(
        "..#..
        .....
        #...#
        .....
        ..#..",
        1
    )]
    #[case(
        "....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....",
        1
    )]
    #[case(
        "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#",
        6
    )]
    #[case(
        "..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..",
        6
    )]
    #[case(
        "#.###
        .##.#
        ##.##
        .#.#.
        .##.#",
        5
    )]
    #[case(
        "#######
        #######
        #######
        #######
        #######
        #######
        #######",
        196
    )]
    fn test_example_input(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(part1(input), expected);
    }
}
