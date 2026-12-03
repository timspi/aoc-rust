use std::{collections::HashMap, time::Instant};

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    // Extract all points
    let mut points = Vec::new();
    for (y, line) in input.lines().enumerate() {
        for (x, char) in line.bytes().enumerate() {
            match char {
                b'#' => points.push((x as i32, y as i32)),
                b'.' => {},
                _ => unreachable!(),
            }
        }
    }
    
    // Create list of pairs of point indices per distance (dx, dy)
    let mut sizes: HashMap<(i32, i32), Vec<(usize, usize)>> = HashMap::new();
    
    // Store each pair in the right size bucket
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            // Only store pairs with dx > 0 to avoid duplicates
            let dx = points[j].0 - points[i].0;
            if dx > 0 {
                let dy = points[j].1 - points[i].1;
                sizes.entry((dx, dy)).or_default().push((i, j));
            }
        }
    }
    // dbg!(&sizes);

    let mut count = 0;
    for ((dx, dy), bucket) in sizes {
        if bucket.len() < 2 {
            // Need at least a pair of point pairs for a square
            continue;
        }
        // For each pair of point pairs, check if a square
        for i in 0..bucket.len() {
            for j in i + 1..bucket.len() {
                let (p1, _p2) = bucket[i];
                let (p3, _p4) = bucket[j];
                
                if points[p1].0 - points[p3].0 != dy {
                    continue;
                }

                if points[p3].1 - points[p1].1 != dx {
                    continue;
                }
                
                // println!("{p1},{_p2},{p3},{_p4}");
                count += 1;
            }
        }
    }
    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = run("..#..
.....
#...#
.....
..#..");
        assert_eq!(result, "1");
    }

    // 0..1..2
    // .......
    // .......
    // 3..4..5
    // .......
    // .......
    // 6..7..8
    #[test]
    fn it_works2() {
        let result = run("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#");
        assert_eq!(result, "6");
    }

    // ..0....
    // ....1..
    // .2....3
    // ...4...
    // 5....6.
    // ..7....
    // ....8..
    #[test]
    fn it_works3() {
        let result = run("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..");
        assert_eq!(result, "6");
    }

    #[test]
    fn it_works4() {
        let result = run("#.###
.##.#
##.##
.#.#.
.##.#");
        assert_eq!(result, "5");

        let result = run("#######
#######
#######
#######
#######
#######
#######");
        assert_eq!(result, "196");
    }
}
