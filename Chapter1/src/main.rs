use std::collections::HashSet;

fn contains_duplicate(nums: &Vec<i32>) -> bool {
    let mut list = HashSet::<i32>::new();

    for i in nums {
        if list.contains(i) {
           return true; 
        }
        list.insert(*i);
    }
   false
}

fn main() {
    let var = vec![1, 4, 4, 2];    
    if contains_duplicate(&var) {
        println!("Duplicates are present\n");
    } else {
        println!("No Duplicates\n");
    }
}
