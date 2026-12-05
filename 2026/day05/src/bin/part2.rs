use std::{collections::HashSet, time::Instant};
use regex::Regex;

fn main() {
    let input = include_str!("./input.txt");
    let now = Instant::now();
    println!("{}   ({} us)", run(input), now.elapsed().as_micros());
}

#[derive(Debug)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

fn run(input: &str) -> String {
    let ins: Vec<Instruction> = input.split(' ').map(|btn| {
        match btn {
            "[oct]" => Instruction::Octal,
            "[bksp]" => Instruction::Backspace,
            btn => {
                let re = Regex::new(r"^\[((?<append>\d)|\*(?<mul>\d)|/(?<div>\d)|(?<replace>\d->\d))\]$").unwrap();
                let capture = re.captures(btn).unwrap();
                dbg!(&capture);
                if let Some(val) = capture.name("append") {
                    Instruction::Append(val.as_str().parse::<u32>().unwrap())
                } else if let Some(val) = capture.name("mul") {
                    Instruction::Multiply(val.as_str().parse::<u32>().unwrap())
                } else if let Some(val) = capture.name("div") {
                    Instruction::Divide(val.as_str().parse::<u32>().unwrap())
                } else if let Some(val) = capture.name("replace") {
                    let mut parts = val.as_str().split("->");
                    Instruction::Replace(parts.next().unwrap().parse::<u32>().unwrap(), parts.next().unwrap().parse::<u32>().unwrap())
                } else {
                    unreachable!()
                }
            }
        }
    }).collect();
    // dbg!(&ins);

    let mut possible_vals = HashSet::new();

    let mut new_vals = HashSet::new();
    new_vals.insert(0);
    possible_vals.insert(0);

    loop {
        let mut next = HashSet::new();
        for val in &new_vals {
            for i in 0..ins.len() {
                let mut val = *val;
                apply_instruction(&mut val, &ins[i]);
                if val < 10000 && !possible_vals.contains(&val) {
                    next.insert(val);
                    possible_vals.insert(val);
                }
            }
        }
        if next.len() == 0 {
            break;
        }
        new_vals = next;
    }
    // dbg!(&possible_vals);

    possible_vals.iter().sum::<u32>().to_string()
}

fn apply_instruction(value: &mut u32, ins: &Instruction) {
    // dbg!(*value);
    match ins {
        Instruction::Append(a) => {
            if *value == 0 {
                *value = *a;
            } else {
                *value = 10 * *value + *a;
            }
        }
        Instruction::Multiply(m) => *value *= *m,
        Instruction::Divide(d) => *value /= *d,
        Instruction::Backspace => *value /= 10,
        Instruction::Octal => *value = format!("{:o}", *value).parse().unwrap(),
        Instruction::Replace(from, to) => *value = value.to_string().replace(&from.to_string(), &to.to_string()).parse().unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = run("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(result, "35332647");
    }
}
