extern crate d7;

use d7::{equation, mutator, operation, parser, permutation};

use equation::Equation;
use mutator::Mutator;
use operation::Operation;
use parser::Parser;
use permutation::Permutation;

fn main() {
    let input = include_str!("./input2.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> i128 {
    let equations = Parser::parse(input);

    let valid_equations: Vec<&Equation> = equations
        .iter()
        .filter(|&equation| {
            let mutator = Mutator::new(equation);

            let permutations =
                mutator.permutations(vec![Operation::Mul, Operation::Add, Operation::Concat]);

            let valid_permutations: Vec<&Permutation> = permutations
                .iter()
                .filter(|&permutation| permutation.valid())
                .collect();

            !valid_permutations.is_empty()
        })
        .collect();

    valid_equations.iter().map(|eq| eq.target()).sum()
}
