use std::str::Lines;

use crate::common::{Grid, GridCoord, GridOffset};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Square {
    Tree,
    Ground,
}

impl Square {
    fn is_tree(self) -> bool {
        self == Square::Tree
    }
}

struct Model {
    grid: Grid<Square>,
}

fn parse_input(input: Lines) -> Model {
    Model {
        grid: Grid::new(input, |c| match c {
            '#' => Square::Tree,
            '.' => Square::Ground,
            _ => panic!("Invalid grid square {c}"),
        }),
    }
}

fn calculate_result(model: Model) -> usize {
    let mut trees2: Vec<Vec<GridCoord>> = Vec::new();
    let trees: Vec<_> = model
        .grid
        .iter_squares()
        .filter_map(|(c, s)| if s.is_tree() { Some(c) } else { None })
        .collect();

    let mut squares = 0;
    for (idx, topleft) in trees.iter().enumerate() {
        for topright in &trees[idx + 1..] {
            if topright.x <= topleft.x {
                // We only care about quadrant to bottom right of topleft
                continue;
                // Note that due to trees[] ordering, these points cannot have higher Y
            }

            let dx = (topright.x - topleft.x) as isize;
            let dy = (topright.y - topleft.y) as isize;

            let bottomleft = model
                .grid
                .get_offset(*topleft, GridOffset { dx: -dy, dy: dx });
            let bottomright = model
                .grid
                .get_offset(*topright, GridOffset { dx: -dy, dy: dx });

            if let Some(Square::Tree) = bottomleft
                && let Some(Square::Tree) = bottomright
            {
                // println!("{topleft:?} {topright:?}");
                squares += 1;
            }
        }
    }
    squares

    // random thought: is there a cool linear algebra solution?
    // e.g. matrix you can multiply by, to detect squares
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
        let data = include_str!("../tests/day3/sample.txt").lines();
        assert_eq!(run(data), 5);
    }

    #[test]
    fn challenge() {
        let data = include_str!("../tests/day3/challenge.txt").lines();
        assert_eq!(run(data), 1119);
    }
}
