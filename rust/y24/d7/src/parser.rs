use std::collections::HashSet;

use equation::Equation;

pub struct Parser {}

impl Parser {
    pub fn parse(input: &str) -> HashSet<Equation> {
        input
            .lines()
            .map(|line| line.trim())
            .map(|line| {
                let (left, right) = line.split_once(":").unwrap();
                Equation::new(
                    left.parse().unwrap(),
                    right
                        .trim()
                        .split(" ")
                        .map(|source| source.parse().unwrap())
                        .collect(),
                )
            })
            .collect()
    }
}
