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

struct Model {
    barcodes: Vec<Vec<Option<Colour>>>,
}

fn parse_input(input: Lines) -> Model {
    Model {
        barcodes: input
            .map(|l| l.chars().map(|c| Colour::from_char(c)).collect())
            .collect(),
    }
}

fn calculate_result(model: Model) -> usize {
    let mut instructions = 0;
    'next: for barcode in model.barcodes {
        // How many unique?
        'newlen: for plen in 1..barcode.len() {
            let mut pattern = barcode[..plen].to_vec();
            for segment in barcode[plen..].chunks(plen) {
                for (i, col) in segment.iter().enumerate() {
                    if let Some(required) = col {
                        if let Some(proposed) = pattern[i] {
                            if *required != proposed {
                                continue 'newlen;
                            }
                        } else {
                            pattern[i] = *col;
                        }
                    }
                }
            }
            println!("{plen}");
            instructions += plen;
            continue 'next;
        }
        // Pattern does not repeat
        println!("{}", barcode.len());
        instructions += barcode.len();

        // start with pattern that long
        // fill in pattern with constraints as we loop through
        // if error, expand length of pattern
    }

    // this feels like something a SAT solver would be good at
    instructions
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
        let data = include_str!("../tests/day4a/sample.txt").lines();
        assert_eq!(run(data), 16);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day4/challenge.txt").lines();
        assert_eq!(run(data), 8144);
    }
}
