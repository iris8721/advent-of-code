use std::collections::HashSet;

fn press(b: &str, v: u128) -> u128 {
    let s = v.to_string();
    if b == "oct" {
        format!("{v:o}").parse().unwrap()
    } else if b == "bksp" {
        v / 10
    } else if let Some(a) = b.strip_prefix('*') {
        v * a.parse::<u128>().unwrap()
    } else if let Some(a) = b.strip_prefix('/') {
        v / a.parse::<u128>().unwrap()
    } else if let Some((a, c)) = b.split_once("->") {
        s.replace(a, c).parse().unwrap()
    } else if v == 0 {
        b.parse().unwrap()
    } else {
        (s + b).parse().unwrap()
    }
}

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let bs: Vec<&str> = s.split_whitespace().map(|b| &b[1..b.len() - 1]).collect();
    let mut seen = HashSet::from([0u128]);
    let mut cur = vec![0u128];
    for _ in 0..3 {
        let mut nxt = vec![];
        for &v in &cur {
            for b in &bs {
                let w = press(b, v);
                if seen.insert(w) {
                    nxt.push(w);
                }
            }
        }
        cur = nxt;
    }
    println!("{}", seen.iter().sum::<u128>());
}
