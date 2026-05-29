fn main() {
    let numbers = vec![2,5,6];
    let mut numbers_iter:i32 = numbers.iter().sum();
    let numbers2:Vec<i32> = numbers.iter().map(|n| n + 1).collect();

    assert_eq!(numbers2 , [2 , 6, 7]);


    // assert_eq!(numbers_iter.next() , Some(&2));
    // assert_eq!(numbers_iter.next() , Some(&5));
    // assert_eq!(numbers_iter.next() , Some(&6));
    // assert_eq!(numbers_iter.next() , None);
    
    println!("{:?}" , numbers_iter);
}
