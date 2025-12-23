extern crate d3;

use d3::{parse_line, Bank};

fn main() {
    let input = include_str!("./input1.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> i32 {
    let lines = input.lines();

    let mut banks: Vec<Bank> = Vec::new();
    for line in lines {
        let nums = parse_line(line.to_string());
        let new_bank = Bank::new(nums);
        banks.push(new_bank);
    }

    banks
        .iter()
        .map(|b| b.max_joltage())
        .sum::<i32>()

}
