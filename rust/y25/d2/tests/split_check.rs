#[cfg(test)]
mod t1 {
    #[test]
    fn split_check1() {
        let (left, right) = d2::split2("11".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check2() {
        let (left, right) = d2::split2("22".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check3() {
        let (left, right) = d2::split2("99".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check4() {
        let (left, right) = d2::split2("101".to_string());
        assert_ne!(left, right);
    }
    #[test]
    fn split_check5() {
        let (left, right) = d2::split2("1010".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check6() {
        let (left, right) = d2::split2("1188511885".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check7() {
        let (left, right) = d2::split2("222222".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check8() {
        let (left, right) = d2::split2("446446".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check9() {
        let (left, right) = d2::split2("38593859".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check10() {
        let (left, right) = d2::split2("55".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check11() {
        let (left, right) = d2::split2("6464".to_string());
        assert_eq!(left, right);
    }
    #[test]
    fn split_check12() {
        let (left, right) = d2::split2("123123".to_string());
        assert_eq!(left, right);
    }
}