#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Equation {
    target: i128,
    sources: Vec<i128>,
}

impl Equation {
    pub fn new(target: i128, sources: Vec<i128>) -> Self {
        Self { target, sources }
    }

    pub fn target(&self) -> i128 {
        self.target
    }

    pub fn sources(&self) -> Vec<i128> {
        self.sources.clone()
    }
}
