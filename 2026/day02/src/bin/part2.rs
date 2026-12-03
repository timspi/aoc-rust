use std::time::Instant;

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    // Actually use different order that maximizes color switch distance
    let mut counts = vec![0; 6];
    for byte in input.as_bytes() {
        let ind = match *byte {
            b'r' => 0,
            b'v' => 1,
            b'b' => 2,
            b'g' => 3,
            b'y' => 4,
            b'o' => 5,
            _ => unreachable!(),
        };
        counts[ind] += 1;
    }
    let mut sum = 0;
    let mut current_color = 0;
    
    for ind in 0..6 {
        let count = counts[ind];
        if count > 0 {
            // Add distance switching from previous available color
            sum += 6 - ind + current_color;
            // Add distance in current color
            sum += (count - 1) * 6;
            // Only update if color was available so color switching distance is calculated correctly
            current_color = ind;
        }
    }
    sum.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = run("vrvbvg");
        assert_eq!(result, "33");

        let result = run("groovyyoyo");
        assert_eq!(result, "55");

        let result = run("roygbvroygbvroygbv");
        assert_eq!(result, "103");
    }
}
