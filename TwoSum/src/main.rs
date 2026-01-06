use std::collections::HashMap;

fn TwoSum(slice : &Vec<i32>, target: i32) -> Vec<i32> {

    let mut map: HashMap<i32,i32> = HashMap::new();
    let mut temp = 0i32;

    for i in 0..slice.len() {
        temp = target - slice[i];

        if map.contains_key(&temp) {
            return vec![i as i32, *map.get(&temp).unwrap() as i32];
        }
        
        map.insert(slice[i], i as i32);
    }

    return vec![0];
}

fn main() {
    
    let vector = vec![0,10,2,3,4];
    println!("The vector is {:?}", TwoSum(&vector, 13));
    

}
