use std::collections::BTreeMap;

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let big: i128 = 1 << 100;
    let mut v: Vec<(i128, i128, i64)> = vec![(-big, big, 1)];
    for l in s.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() < 5 {
            continue;
        }
        let f = |(a, b): (i128, i128)| {
            if w[2] == "acc" {
                let x: i128 = w[4].parse().unwrap();
                (a + x, b + x)
            } else {
                let x: i128 = w[2].parse().unwrap();
                (x - b, x - a)
            }
        };
        let mut d: BTreeMap<i128, i64> = BTreeMap::new();
        let mut add = |(a, b): (i128, i128), c: i64| {
            *d.entry(a).or_insert(0) += c;
            *d.entry(b + 1).or_insert(0) -= c;
        };
        for (a, b, c) in v {
            if w.len() == 5 {
                add(f((a, b)), c);
                continue;
            }
            let y: i128 = w[8].parse().unwrap();
            let (lo, hi) = if w[7] == "<" { (a, b.min(y - 1)) } else { (a.max(y + 1), b) };
            if lo > hi {
                add((a, b), c);
                continue;
            }
            add(f((lo, hi)), c);
            if a < lo {
                add((a, lo - 1), c);
            }
            if hi < b {
                add((hi + 1, b), c);
            }
        }
        v = vec![];
        let mut c = 0;
        let mut it = d.into_iter().peekable();
        while let Some((x, dc)) = it.next() {
            c += dc;
            if let Some(&(nx, _)) = it.peek() {
                if c != 0 {
                    v.push((x, nx - 1, c));
                }
            }
        }
    }
    println!("{}", v.iter().filter(|&&(a, b, _)| a <= 2026 && 2026 <= b).map(|p| p.2).sum::<i64>());
}
