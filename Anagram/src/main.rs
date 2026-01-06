fn isAnagram(s1: &String, s2: &String) -> bool {

    if s1.len() != s2.len() {
        return false;
    }

    let mut var = [0i32; 26];

    for (c1,c2) in s1.bytes().zip(s2.bytes()) {
    

        var[(c1 - b'a') as usize] += 1;
        var[(c2 - b'a') as usize] -= 1; 
    }
    
    var.iter().all( |&x| x== 0)
}

fn main() {
    
    let S1 = String::from("abcd");
    let S2 = String::from("dcbf");

    if isAnagram(&S1, &S2) {
        println!("It is anangram");
    } else {
        println!("It is not an Anagram");
    }
}
