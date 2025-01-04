#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Operation {
    Add,
    Mul,
    Concat,
}

impl Operation {
    pub fn calculate(&self, a: i128, b: i128) -> i128 {
        match self {
            Operation::Add => a + b,
            Operation::Mul => a * b,
            Operation::Concat => format!("{}{}", a, b).parse().unwrap(),
        }
    }
    pub fn all() -> Vec<Operation> {
        vec![Operation::Add, Operation::Mul, Operation::Concat]
    }
}
