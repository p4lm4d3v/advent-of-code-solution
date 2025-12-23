use std::fmt::{format, Debug, Formatter};
use std::process::id;

pub struct Battery(i32);

pub struct Bank {
    batteries: Vec<Battery>,
}

impl Debug for Battery {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.0))
    }
}

impl Debug for Bank {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "[{}]",
            self.batteries
                .iter()
                .map(|b| b.0.to_string())
                .collect::<Vec<_>>()
                .join("|")
        ))
    }
}

impl Bank {
    pub fn new(nums: Vec<i32>) -> Bank {
        Self {
            batteries: nums.iter().map(|&i| Battery(i)).collect(),
        }
    }

    pub fn max_joltage(&self) -> i32 {
        let nums = self.batteries.iter().map(|b| b.0).collect::<Vec<_>>();
        let mut joltages: Vec<i32> = vec![];

        for (i, &a) in nums.iter().enumerate() {
            for (j, &b) in nums.iter().enumerate().skip(i + 1) {
                let joltage = a * 10 + b;
                joltages.push(joltage);
            }
        }

        *joltages.iter().max().unwrap()
    }
}

pub fn max_with_idx(list: &Vec<i32>) -> (i32, usize) {
    let mut max = i32::MIN;
    let mut idx = 0;
    for (i, &item) in list.iter().enumerate() {
        if item > max {
            max = item;
            idx = i;
        }
    }
    return (max, idx);
}

pub fn parse_line(line: String) -> Vec<i32> {
    line.chars()
        .map(|c| {
            c.to_string()
                .parse::<i32>()
                .expect(&format!("Could not parse: {}", c))
        })
        .collect()
}
