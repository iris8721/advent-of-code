use std::collections::HashMap;

fn get<'a>(k: &'a str, r: &HashMap<&'a str, Vec<&'a str>>, m: &mut HashMap<&'a str, (i64, i64)>) -> (i64, i64) {
    if let Some(&p) = m.get(k) {
        return p;
    }
    let w = &r[k];
    let p = if w[0] == "at" {
        let (x, y) = w[1].split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    } else if w[0] == "between" {
        let (a, b) = (get(w[1], r, m), get(w[3], r, m));
        ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
    } else {
        let (x, y) = w[0].split_once(',').unwrap();
        let a = get(w[2], r, m);
        (a.0 + x.parse::<i64>().unwrap(), a.1 + y.parse::<i64>().unwrap())
    };
    m.insert(k, p);
    p
}

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut r = HashMap::new();
    for l in s.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() > 2 {
            r.insert(w[0], w[2..].to_vec());
        }
    }
    let p = get("SHOVEL", &r, &mut HashMap::new());
    println!("{},{}", p.0, p.1);
}
