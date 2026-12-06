use std::{collections::HashSet, str::Lines};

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
    fn apply(self, prev: usize) -> Option<usize> {
        let res = match self {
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
        };

        if res < 10000 {
            return Some(res);
        } else {
            return None;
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
    let mut nums: HashSet<usize> = HashSet::new();

    // TODO: could some form of tree work, vec holds refs to all leaf nodes somehow?
    let mut queue: Vec<Vec<Instr>> = vec![Vec::new()];
    while let Some(seq) = queue.pop() {
        for instr in model.avail.iter() {
            let mut next_seq = seq.clone();
            next_seq.push(*instr);

            if let Some(res) = next_seq.iter().try_fold(0, |acc, x| x.apply(acc)) {
                if nums.insert(res) {
                    queue.push(next_seq);
                }
            }
        }
    }

    // Total of all numbers
    nums.iter().fold(0, |acc, x| {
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
        assert_eq!(run(data), 35332647);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day5/challenge.txt").lines();
        assert_eq!(run(data), 39998223);
    }
}
