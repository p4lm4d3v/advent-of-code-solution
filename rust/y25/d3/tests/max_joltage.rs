extern crate d3;

#[cfg(test)]
mod t1 {
    #[test]
    fn max_joltage1() {
        let bank = d3::Bank::new(d3::parse_line("987654321111111".to_string()));
        assert_eq!(bank.max_joltage(), 98);
    }
    #[test]
    fn max_joltage2() {
        let bank = d3::Bank::new(d3::parse_line("811111111111119".to_string()));
        assert_eq!(bank.max_joltage(), 89);
    }
    #[test]
    fn max_joltage3() {
        let bank = d3::Bank::new(d3::parse_line("234234234234278".to_string()));
        assert_eq!(bank.max_joltage(), 78);
    }
    #[test]
    fn max_joltage4() {
        let bank = d3::Bank::new(d3::parse_line("818181911112111".to_string()));
        assert_eq!(bank.max_joltage(), 92);
    }
}
