use std::time::Instant;

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    let mut sum = 0;
    for line in input.lines() {
        let line = line.as_bytes();
        sum += check_code(line);
    }
    sum.to_string()
}

fn check_code(line: &[u8]) -> usize {
    // Check every instruction size starting from 1
    'instr: for size in 1..=line.len() {
        // For every position in the instruction, all coming parts must match
        for i in 0..size {
            let mut ind = i;
            let mut color = None;
            while ind < line.len() {
                if line[ind] != b'?' {
                    if color.is_some_and(|c| c != line[ind]) {
                        // Fail, check next size
                        continue 'instr;
                    } else {
                        color = Some(line[ind]);
                    }
                }
                ind += size;
            }
        }
        return size;
    }
    line.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = run("rgbrgbrgbr");
        assert_eq!(result, "3");

        assert_eq!(run("?rv"), "2");
        assert_eq!(run("o??v???y"), "5");
        assert_eq!(run("??bg?v??"), "4");
        assert_eq!(run("??b?????"), "1");
        assert_eq!(run("???"), "1");
    }
}
