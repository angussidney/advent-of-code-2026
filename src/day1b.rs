use std::{collections::HashMap, str::Lines};

struct Model {
    ids: Vec<usize>,
}

fn parse_input(input: Lines) -> Model {
    Model {
        ids: input.map(|id| id.parse().unwrap()).collect(),
    }
}

fn calculate_result(model: Model) -> usize {
    let mut freqs = HashMap::new();
    model.ids.iter().for_each(|id| {
        let freq = freqs.get(id).unwrap_or(&0);
        freqs.insert(id, freq + 1);
    });

    let mut ordered = freqs.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|(_, freq)| *freq);

    let first = ordered[0];
    let second = ordered[1];
    let third = ordered[2];

    *first.0 * *second.0 * *third.0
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
        let data = include_str!("../tests/day1/sample.txt").lines();
        assert_eq!(run(data), 193050);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day1/challenge.txt").lines();
        assert_eq!(run(data), 27766011);
    }
}
