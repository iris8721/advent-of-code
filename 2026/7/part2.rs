use std::collections::HashMap;

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut id: HashMap<&str, usize> = HashMap::new();
    let mut rows: Vec<(Vec<(&str, f64)>, f64, f64)> = vec![];
    for l in s.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() < 3 {
            continue;
        }
        let r = if w[2] == "at" {
            let (x, y) = w[3].split_once(',').unwrap();
            (vec![(w[0], 1.0)], x.parse().unwrap(), y.parse().unwrap())
        } else if w[2] == "between" {
            (vec![(w[0], 2.0), (w[3], -1.0), (w[5], -1.0)], 0.0, 0.0)
        } else {
            let (x, y) = w[2].split_once(',').unwrap();
            (vec![(w[0], 1.0), (w[4], -1.0)], x.parse().unwrap(), y.parse().unwrap())
        };
        for &(n, _) in &r.0 {
            let k = id.len();
            id.entry(n).or_insert(k);
        }
        rows.push(r);
    }
    let n = id.len();
    let mut a: Vec<Vec<f64>> = rows
        .iter()
        .map(|(t, x, y)| {
            let mut v = vec![0.0; n + 2];
            for &(k, c) in t {
                v[id[k]] += c;
            }
            v[n] = *x;
            v[n + 1] = *y;
            v
        })
        .collect();
    let mut piv = vec![];
    let mut r = 0;
    for c in 0..n {
        let Some(p) = (r..a.len()).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())) else { break };
        if a[p][c].abs() < 1e-9 {
            continue;
        }
        a.swap(r, p);
        let d = a[r][c];
        for v in a[r].iter_mut() {
            *v /= d;
        }
        for i in 0..a.len() {
            if i != r && a[i][c] != 0.0 {
                let f = a[i][c];
                for j in c..n + 2 {
                    a[i][j] -= f * a[r][j];
                }
            }
        }
        piv.push(c);
        r += 1;
    }
    let x = id["X"];
    let i = piv.iter().position(|&c| c == x).unwrap();
    println!("{},{}", a[i][n].round(), a[i][n + 1].round());
}
