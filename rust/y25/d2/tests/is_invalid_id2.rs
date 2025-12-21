#[cfg(test)]
mod t2 {
    #[test]
    fn is_invalid_id2_1() {
        assert!(d2::is_invalid_id2(11));
    }
    #[test]
    fn is_invalid_id2_2() {
        assert!(d2::is_invalid_id2(22));
    }
    #[test]
    fn is_invalid_id2_3() {
        assert!(d2::is_invalid_id2(99));
    }
    #[test]
    fn is_invalid_id2_4() {
        assert!(!d2::is_invalid_id2(101));
    }
    #[test]
    fn is_invalid_id2_5() {
        assert!(d2::is_invalid_id2(1010));
    }
    #[test]
    fn is_invalid_id2_6() {
        assert!(d2::is_invalid_id2(1188511885));
    }
    #[test]
    fn is_invalid_id2_7() {
        assert!(d2::is_invalid_id2(222222));
    }
    #[test]
    fn is_invalid_id2_8() {
        assert!(d2::is_invalid_id2(446446));
    }
    #[test]
    fn is_invalid_id2_9() {
        assert!(d2::is_invalid_id2(38593859));
    }
    #[test]
    fn is_invalid_id2_10() {
        assert!(d2::is_invalid_id2(55));
    }
    #[test]
    fn is_invalid_id2_11() {
        assert!(d2::is_invalid_id2(6464));
    }
    #[test]
    fn is_invalid_id2_12() {
        assert!(d2::is_invalid_id2(123123));
    }
    #[test]
    fn is_invalid_id2_13() {
        assert!(d2::is_invalid_id2(12341234));
    }
    #[test]
    fn is_invalid_id2_14() {
        assert!(d2::is_invalid_id2(123123123));
    }
    #[test]
    fn is_invalid_id2_15() {
        assert!(d2::is_invalid_id2(1212121212));
    }
    #[test]
    fn is_invalid_id2_16() {
        assert!(d2::is_invalid_id2(1111111));
    }

}