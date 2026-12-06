use std::str::Lines;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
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

    fn prev(self) -> Colour {
        match self {
            Colour::Red => Colour::Violet,
            Colour::Orange => Colour::Red,
            Colour::Yellow => Colour::Orange,
            Colour::Green => Colour::Yellow,
            Colour::Blue => Colour::Green,
            Colour::Violet => Colour::Blue,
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
                // print!("{x}");
                Colour::from_char(x)
            })
            .collect(),
    }
}

fn calculate_result(model: Model) -> usize {
    let mut moves = Vec::new();
    let mut curr = Colour::Red;

    let mut freqs = [0, 0, 0, 0, 0, 0];
    for mv in model.program {
        freqs[mv as usize] += 1;
    }

    'nomore: loop {
        let mut next = curr;
        loop {
            let next_idx = next as usize;

            if freqs[next_idx] == 0 {
                // Prevent infinite looping once all options exhausted
                if next.prev() == curr {
                    break 'nomore;
                } else {
                    next = next.prev();
                    continue;
                }
            }

            freqs[next_idx] -= 1;
            moves.push(next);
            curr = next;
            break;
        }
    }

    let dist = moves.iter().enumerate().fold(0, |acc, (idx, col)| {
        if idx < moves.len() - 1 {
            acc + col.dist_to(moves[idx + 1])
        } else {
            acc
        }
    });

    // Account for first step
    dist + Colour::Red.dist_to(moves[0])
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
        let data = include_str!("../tests/day2b/sample.txt").lines();
        assert_eq!(run(data), 32);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day2/challenge.txt").lines();
        assert_eq!(run(data), 5815);
    }
}
