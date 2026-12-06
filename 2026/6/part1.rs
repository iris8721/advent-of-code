use std::collections::{HashMap, HashSet};

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut g: HashMap<u32, HashSet<u32>> = HashMap::new();
    for l in s.lines().filter(|l| !l.trim().is_empty()) {
        let (a, r) = l.trim().split_once('-').unwrap();
        let a: u32 = a.parse().unwrap();
        for b in r.split(',') {
            let b: u32 = b.parse().unwrap();
            g.entry(a).or_default().insert(b);
            g.entry(b).or_default().insert(a);
        }
    }
    while g.len() > 1 {
        let out: Vec<u32> = g.iter().filter(|(_, e)| e.len() < 4).map(|(&k, _)| k).collect();
        for k in &out {
            g.remove(k);
        }
        for e in g.values_mut() {
            e.retain(|k| !out.contains(k));
        }
    }
    println!("{}", g.keys().next().unwrap());
}
