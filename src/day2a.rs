use std::str::Lines;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Colour {
    Red,    // 0
    Orange, // 1
    Yellow, // 2
    Green,  // 3
    Blue,
    Violet,
}

impl Colour {
    fn dist_to(self, colour: Colour) -> usize {
        let start = self as usize;
        let end = colour as usize;
        if start < end {
            return end - start;
        } else if start > end {
            return 6 - start + end;
        } else {
            return 6;
        }
    }

    fn from_char(chr: char) -> Self {
        match chr {
            'r' => Colour::Red,
            'o' => Colour::Orange,
            'y' => Colour::Yellow,
            'g' => Colour::Green,
            'b' => Colour::Blue,
            'v' => Colour::Violet,
            _ => panic!("Invalid colour {chr}"),
        }
    }
}

struct Model {
    program: Vec<Colour>,
}

fn parse_input(input: Lines) -> Model {
    Model {
        program: input
            .peekable()
            .peek()
            .unwrap()
            .chars()
            .map(|x| {
                print!("{x}");
                Colour::from_char(x)
            })
            .collect(),
    }
}

fn calculate_result(model: Model) -> usize {
    let dist = model.program.iter().enumerate().fold(0, |acc, (idx, col)| {
        if idx < model.program.len() - 1 {
            acc + col.dist_to(model.program[idx + 1])
        } else {
            acc
        }
    });

    // Account for first step
    dist + Colour::Red.dist_to(model.program[0])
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
        let data = include_str!("../tests/day2/sample.txt").lines();
        assert_eq!(run(data), 16);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day2/challenge.txt").lines();
        assert_eq!(run(data), 3529);
    }
}
