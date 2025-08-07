//Return the true when number is even False otherwise

pub fn iseven(n : i32)-> bool{
    n % 2  == 0
}
 #[cfg(test)]

 mod  tests{
  use super::*;

  #[test]

  fn test_positive_even(){
    
    assert_eq!(iseven(10) , true)
  }
  #[test]
  fn test_positive_odd(){
    assert_eq!(iseven(7), false)
  }
  #[test]
  fn test_is_zero(){
    assert_eq!(iseven(0) , true);
  }
  #[test]
  fn test_is_negetive_even(){
    assert_eq!(iseven(-4), true);
  }
  #[test]
  fn test_is_negetive_odd(){
    assert_eq!(iseven(-5),false);
  }
 }