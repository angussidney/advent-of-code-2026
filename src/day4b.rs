use std::{fmt::Display, str::Lines};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colour {
    fn from_char(chr: char) -> Option<Self> {
        match chr {
            'r' => Some(Colour::Red),
            'o' => Some(Colour::Orange),
            'y' => Some(Colour::Yellow),
            'g' => Some(Colour::Green),
            'b' => Some(Colour::Blue),
            'v' => Some(Colour::Violet),
            '?' => None,
            _ => panic!("Invalid colour {chr}"),
        }
    }
}

impl Display for Colour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Colour::Red => "r",
                Colour::Blue => "b",
                Colour::Green => "g",
                Colour::Orange => "o",
                Colour::Violet => "v",
                Colour::Yellow => "y",
            }
        )
    }
}

struct Model {
    barcode: Vec<Option<Colour>>,
}

fn parse_input(input: Lines) -> Model {
    Model {
        barcode: input
            .map(|l| l.chars().map(|c| Colour::from_char(c)))
            .flatten()
            .collect(),
    }
}

fn calculate_result(model: Model) -> usize {
    'newlen: for plen in 1..model.barcode.len() {
        let mut pattern = model.barcode[..plen].to_vec();
        for segment in model.barcode[plen..].chunks(plen) {
            for (i, col) in segment.iter().enumerate() {
                if let Some(required) = col {
                    if let Some(proposed) = pattern[i] {
                        if *required != proposed {
                            //     print!("{plen} ");
                            //     for c in pattern {
                            //         if let Some(c) = c {
                            //             print!("{c}");
                            //         } else {
                            //             print!("?");
                            //         }
                            //     }
                            //     println!("req-{required} prop-{proposed} idx-{i}");
                            continue 'newlen;
                        }
                    } else {
                        pattern[i] = *col;
                    }
                }
            }
        }
        println!("{plen}");
        return plen;
    }
    // Pattern does not repeat
    println!("{}", model.barcode.len());
    return model.barcode.len();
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
        let data = include_str!("../tests/day4b/sample.txt").lines();
        assert_eq!(run(data), 16);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day4/challenge.txt").lines();
        assert_eq!(run(data), 1932);
    }
}
