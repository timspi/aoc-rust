use std::{collections::HashMap, time::Instant};

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

fn run(input: &str) -> String {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for line in input.lines() {
        counts.entry(line.parse::<u32>().unwrap()).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut counts: Vec<(u32, u32)> = counts.into_iter().collect();
    counts.sort_by_key(|(_, c)| *c);
    let res = counts.get(0).unwrap().0 * counts.get(1).unwrap().0 * counts.get(2).unwrap().0;
    res.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = run("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76");
        assert_eq!(result, "193050");
    }
}
