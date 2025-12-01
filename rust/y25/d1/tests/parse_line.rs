#[cfg(test)]
mod t1 {
    #[test]
    fn parse_line1() {
      let result = d1:: parse_line("L68");
      assert_eq!(result, d1::Op::Sub(68));

    }
    #[test]
    fn parse_line2() {
      let result = d1::parse_line("L30");
      assert_eq!(result, d1::Op::Sub(30));

    }
    #[test]
    fn parse_line3() {
      let result = d1::parse_line("R48");
      assert_eq!(result, d1::Op::Add(48));

    }
    #[test]
    fn parse_line4() {
      let result = d1::parse_line("L5");
      assert_eq!(result, d1::Op::Sub(5));

    }
    #[test]
    fn parse_line5() {
      let result = d1::parse_line("R60");
      assert_eq!(result, d1::Op::Add(60));

    }
    #[test]
    fn parse_line6() {
      let result = d1::parse_line("L55");
      assert_eq!(result, d1::Op::Sub(55));

    }
    #[test]
    fn parse_line7() {
      let result = d1::parse_line("L1");
      assert_eq!(result, d1::Op::Sub(1));

    }
    #[test]
    fn parse_line8() {
      let result = d1::parse_line("L99");
      assert_eq!(result, d1::Op::Sub(99));

    }
    #[test]
    fn parse_line9() {
      let result = d1::parse_line("R14");
      assert_eq!(result, d1::Op::Add(14));

    }
    #[test]
    fn parse_line10() {
      let result = d1::parse_line("L82");
      assert_eq!(result, d1::Op::Sub(82));

    }

}
