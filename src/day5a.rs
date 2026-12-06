use std::{collections::HashMap, str::Lines};

#[derive(Debug, Clone, Copy)]
#[allow(unused)]
enum Instr {
    Digit(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

impl Instr {
    fn apply(self, prev: usize) -> usize {
        match self {
            Instr::Digit(n) => prev * 10 + n,
            Instr::Multiply(n) => prev * n,
            Instr::Divide(n) => prev / n,
            Instr::Replace(m, n) => {
                let m_chr = m.to_string().chars().next().unwrap();
                let n_chr = n.to_string().chars().next().unwrap();
                prev.to_string()
                    .chars()
                    .map(|c| if c == m_chr { n_chr } else { c })
                    .collect::<String>()
                    .parse()
                    .unwrap()
            }
            Instr::Oct => format!("{prev:o}").parse().unwrap(),
            Instr::Backspace => prev / 10,
        }
    }
}

struct Model {
    avail: Vec<Instr>,
}

fn str_to_instr(str: &str) -> Instr {
    match str.len() {
        1 => Instr::Digit(str.parse().unwrap()),
        2 => {
            let mut cs = str.chars();
            let op = cs.next().unwrap();
            let digit = cs.next().unwrap().to_digit(10).unwrap() as usize;
            match op {
                '*' => Instr::Multiply(digit),
                '/' => Instr::Divide(digit),
                _ => panic!("Invalid operation {op}"),
            }
        }
        3 => Instr::Oct,
        4 => {
            let mut cs = str.chars();
            let first = cs.next().unwrap();
            if first == 'b' {
                return Instr::Backspace;
            }

            cs.next();
            cs.next();
            let last = cs.next().unwrap();
            Instr::Replace(
                first.to_digit(10).unwrap() as usize,
                last.to_digit(10).unwrap() as usize,
            )
        }
        _ => panic!("Invalid button {str}"),
    }
}

fn parse_input(input: Lines) -> Model {
    let buttons = input
        .peekable()
        .peek()
        .unwrap()
        .split_ascii_whitespace()
        .map(|s| s.strip_prefix("[").unwrap().strip_suffix("]").unwrap())
        .map(|b| str_to_instr(b))
        .collect();

    println!("{buttons:?}");
    Model { avail: buttons }
}

fn calculate_result(model: Model) -> usize {
    // hash table of values calculated so far, with vec of instrs
    let mut nums: HashMap<usize, Vec<&Instr>> = HashMap::new();

    const MAX_PRESSES: usize = 3;
    let base = model.avail.len();

    for mut num in 0..base.pow(MAX_PRESSES as u32) {
        let mut indexes: [usize; MAX_PRESSES] = [0; MAX_PRESSES];
        for idx in 0..MAX_PRESSES {
            indexes[idx] = num % base;
            num = num / base;
        }

        let instrs: Vec<&Instr> = Vec::from(indexes.map(|i| &model.avail[i]));

        let mut val = 0;
        for instr in instrs.iter() {
            val = instr.apply(val);
        }
        // println!("{val} {instrs:?}");
        nums.insert(val, instrs);
    }

    // Total of all numbers
    nums.keys().fold(0, |acc, x| {
        // println!("{x}");
        acc + x
    })
}

pub fn run(input: Lines) -> usize {
    let model = parse_input(input);
    return calculate_result(model);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let data = include_str!("../tests/day5/sample.txt").lines();
        assert_eq!(run(data), 4268);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day5/challenge.txt").lines();
        assert_eq!(run(data), 17816);
    }
}
