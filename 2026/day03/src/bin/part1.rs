use std::time::Instant;

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    // Create list of pairs of points per row
    let mut rows = Vec::new();
    for line in input.lines() {
        let mut points = Vec::new();
        for (ind, char) in line.bytes().enumerate() {
            match char {
                b'#' => points.push(ind),
                b'.' => {},
                _ => unreachable!(),
            }
        }
        let mut pairs = Vec::new();
        for i in 0..points.len() {
            for j in i + 1..points.len() {
                pairs.push((points[i], points[j]));
            }
        }
        rows.push(pairs);
    }
    let mut count = 0;
    for i in 0..rows.len() {
        for j in i + 1..rows.len() {
            let size = j - i;
            for pair in &rows[i] {
                if size == (pair.1 - pair.0) && rows[j].contains(pair) {
                    count += 1;
                }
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
        let result = run("#...#
.....
..#.#
.....
#.#.#");
        assert_eq!(result, "2");
    }

    #[test]
    fn it_works2() {
        let result = run("#.#.#
.....
#.#.#
.....
#.#.#");
        assert_eq!(result, "5");
    }
}
