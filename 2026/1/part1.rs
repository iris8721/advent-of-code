use std::collections::HashMap;

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut m: HashMap<u64, u32> = HashMap::new();
    for x in s.split_whitespace() {
        *m.entry(x.parse().unwrap()).or_insert(0) += 1;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("{}", v[0].0 * v[1].0 * v[2].0);
}
