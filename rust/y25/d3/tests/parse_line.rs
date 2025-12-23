extern crate d3;

#[cfg(test)]
mod t1 {
    #[test]
    fn parse_line1() {
        let line = "987654321111111";
        let nums = vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 1, 1, 1, 1, 1, 1];
        assert_eq!(nums, d3::parse_line(line.to_string()));
    }
    #[test]
    fn parse_line2() {
        let line = "811111111111119";
        let nums = vec![8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 9];
        assert_eq!(nums, d3::parse_line(line.to_string()));
    }
    #[test]
    fn parse_line3() {
        let line = "234234234234278";
        let nums = vec![2, 3, 4, 2, 3, 4, 2, 3, 4, 2, 3, 4, 2, 7, 8];
        assert_eq!(nums, d3::parse_line(line.to_string()));
    }
    #[test]
    fn parse_line4() {
        let line = "818181911112111";
        let nums = vec![8, 1, 8, 1, 8, 1, 9, 1, 1, 1, 1, 2, 1, 1, 1];
        assert_eq!(nums, d3::parse_line(line.to_string()));
    }
}
