use std::time::Instant;

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    let input = input.replace('\n', "");
    let len = check_code(input.as_bytes());
    len.to_string()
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
        let result = run("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r");
        assert_eq!(result, "16");
    }
}
