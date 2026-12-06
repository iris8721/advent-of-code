use std::collections::{HashMap, VecDeque};

fn bfs(g: &HashMap<u32, Vec<u32>>, s: u32) -> HashMap<u32, i64> {
    let mut d = HashMap::from([(s, 0)]);
    let mut q = VecDeque::from([s]);
    while let Some(u) = q.pop_front() {
        let du = d[&u];
        for &v in &g[&u] {
            if !d.contains_key(&v) {
                d.insert(v, du + 1);
                q.push_back(v);
            }
        }
    }
    d
}

fn main() {
    let pts = [(47, 30), (29, 59), (56, 35)];
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut g: HashMap<u32, Vec<u32>> = HashMap::new();
    for l in s.lines().filter(|l| !l.trim().is_empty()) {
        let (a, r) = l.trim().split_once('-').unwrap();
        let a: u32 = a.parse().unwrap();
        for b in r.split(',') {
            let b: u32 = b.parse().unwrap();
            g.entry(a).or_default().push(b);
            g.entry(b).or_default().push(a);
        }
    }
    let n = (g.len() as f64).sqrt().round() as i64;
    let a = *g.iter().find(|(_, e)| e.len() == 2).unwrap().0;
    let da = bfs(&g, a);
    let b = *g.iter().find(|(k, e)| e.len() == 2 && da[*k] == n - 1).unwrap().0;
    let db = bfs(&g, b);
    let rc = |k: u32| {
        let c = (da[&k] - db[&k] + n - 1) / 2;
        (da[&k] - c, c)
    };
    let l: Vec<(i64, i64)> = (1..=3).map(rc).collect();
    for m in [[1, 0, 0, 1], [0, 1, 1, 0]] {
        for sx in [1, -1] {
            for sy in [1, -1] {
                let f = |(r, c): (i64, i64)| (sx * (m[0] * r + m[1] * c), sy * (m[2] * r + m[3] * c));
                let (x0, y0) = f(l[0]);
                let (tx, ty) = (pts[0].0 - x0, pts[0].1 - y0);
                if (1..3).all(|i| {
                    let (x, y) = f(l[i]);
                    (x + tx, y + ty) == pts[i]
                }) {
                    let (x, y) = f(rc(2026));
                    println!("{},{}", x + tx, y + ty);
                    return;
                }
            }
        }
    }
}
