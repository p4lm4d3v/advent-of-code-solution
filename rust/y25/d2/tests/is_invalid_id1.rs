#[cfg(test)]
mod t1 {
    #[test]
    fn is_invalid_id1_1() {
        assert!(d2::is_invalid_id1(11));
        
    }
    #[test]
    fn is_invalid_id1_2() {
        assert!(d2::is_invalid_id1(22));
        
    }
    #[test]
    fn is_invalid_id1_3() {
        assert!(d2::is_invalid_id1(99));
        
    }
    #[test]
    fn is_invalid_id1_4() {
        assert!(!d2::is_invalid_id1(101));
        
    }
    #[test]
    fn is_invalid_id1_5() {
        assert!(d2::is_invalid_id1(1010));
        
    }
    #[test]
    fn is_invalid_id1_6() {
        assert!(d2::is_invalid_id1(1188511885));
        
    }
    #[test]
    fn is_invalid_id1_7() {
        assert!(d2::is_invalid_id1(222222));
        
    }
    #[test]
    fn is_invalid_id1_8() {
        assert!(d2::is_invalid_id1(446446));
        
    }
    #[test]
    fn is_invalid_id1_9() {
        assert!(d2::is_invalid_id1(38593859));
        
    }
    #[test]
    fn is_invalid_id1_10() {
        assert!(d2::is_invalid_id1(55));
        
    }
    #[test]
    fn is_invalid_id1_11() {
        assert!(d2::is_invalid_id1(6464));
        
    }
    #[test]
    fn is_invalid_id1_12() {
        assert!(d2::is_invalid_id1(123123));
        
    }
}