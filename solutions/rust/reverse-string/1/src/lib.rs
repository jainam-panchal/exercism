pub fn reverse(input: &str) -> String {
    let mut val: Vec<char> = input.chars().collect();
    let n = val.len();
    
    for i in 0..n/2 {
        val.swap(i, n-1-i);
    }

    val.into_iter().collect()
    
}
