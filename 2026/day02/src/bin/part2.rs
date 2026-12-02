use std::time::Instant;

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    let mut counts = vec![0; 6];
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
        counts[ind] += 1;
    }
    let mut sum = 6; // +6 for first r -> r, this only works if there is at least one red instruction!
    
    for i in 0..6 {
        // Need to check in order 0 5 4 3 2 1
        let ind = (6 - i) % 6;
        let count = counts[ind];
        if count > 0 {
            sum += (count - 1) * 6;

            if i < 5 {
                let next_ind = (6 - i + 1) % 6;
                if counts[next_ind] > 0 {
                    sum += 5;
                } else {
                    sum += 4; // this only works if there are no consecutive colors with no instructions!
                }
            }
        }

    }
    sum.to_string()
}
