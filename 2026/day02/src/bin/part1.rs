use std::time::Instant;

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    let mut distance = 0;
    let mut pos = 0;
    for byte in input.as_bytes() {
        let ind = match *byte {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        };

        let delta = if ind == pos {
            6
        } else if ind > pos {
            ind - pos
        }  else {
            6 - pos + ind
        };
        distance += delta;
        pos = distance % 6;
    }
    distance.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = run("obbvb");
        assert_eq!(result, "16");
    }
}
