use std::collections::{HashMap, HashSet};

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap().replace('\r', "");
    let mut p = 1u64;
    for b in s.trim().split("\n\n") {
        let g: Vec<&[u8]> = b.lines().map(|l| l.as_bytes()).collect();
        let mut mv: Vec<Vec<[usize; 4]>> = vec![];
        let mut sh: Vec<Vec<bool>> = vec![];
        for r in 0..g.len() {
            for c in 0..g[0].len() {
                if g[r][c] != b'@' {
                    continue;
                }
                let mut id = HashMap::from([((r, c), 0usize)]);
                let mut cs = vec![(r, c)];
                let mut i = 0;
                while i < cs.len() {
                    let (y, x) = cs[i];
                    for n in [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)] {
                        if g[n.0][n.1] != b'#' && !id.contains_key(&n) {
                            id.insert(n, cs.len());
                            cs.push(n);
                        }
                    }
                    i += 1;
                }
                mv.push(cs.iter().map(|&(y, x)| {
                    [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)].map(|n| *id.get(&n).unwrap_or(&id[&(y, x)]))
                }).collect());
                sh.push(cs.iter().map(|&(y, x)| g[y][x] == b'S').collect());
            }
        }
        let m = mv.len();
        let mut pd = HashMap::new();
        for i in 0..m {
            for j in i + 1..m {
                let (a, b) = (mv[i].len(), mv[j].len());
                let mut rev = vec![vec![]; a * b];
                for x in 0..a {
                    for y in 0..b {
                        for d in 0..4 {
                            rev[mv[i][x][d] * b + mv[j][y][d]].push(x * b + y);
                        }
                    }
                }
                let mut dist = vec![u32::MAX; a * b];
                let mut q: Vec<usize> = (0..a * b).filter(|&z| sh[i][z / b] && sh[j][z % b]).collect();
                for &z in &q {
                    dist[z] = 0;
                }
                let mut k = 0;
                while k < q.len() {
                    let z = q[k];
                    for &w in &rev[z] {
                        if dist[w] == u32::MAX {
                            dist[w] = dist[z] + 1;
                            q.push(w);
                        }
                    }
                    k += 1;
                }
                pd.insert((i, j), (b, dist));
            }
        }
        let h = |v: &[usize]| {
            let mut r = 0;
            for i in 0..m {
                if !sh[i][v[i]] {
                    r = r.max(1);
                }
                for j in i + 1..m {
                    let (b, d) = &pd[&(i, j)];
                    r = r.max(d[v[i] * b + v[j]]);
                }
            }
            r
        };
        let k = 64 - (mv.iter().map(|x| x.len()).max().unwrap() as u64).leading_zeros();
        let enc = |v: &[usize]| v.iter().fold(0u64, |a, &x| a << k | x as u64);
        let st = vec![0usize; m];
        let h0 = h(&st) as usize;
        let mut bk: Vec<Vec<(u32, Vec<usize>)>> = vec![vec![]; h0 + 1];
        bk[h0].push((0, st));
        let mut done = HashSet::new();
        let mut f = 0;
        let ans = 'o: loop {
            while let Some((gc, v)) = bk[f].pop() {
                if !done.insert(enc(&v)) {
                    continue;
                }
                if (0..m).all(|i| sh[i][v[i]]) {
                    break 'o gc;
                }
                for d in 0..4 {
                    let w: Vec<usize> = (0..m).map(|i| mv[i][v[i]][d]).collect();
                    let hw = h(&w);
                    if hw == u32::MAX || done.contains(&enc(&w)) {
                        continue;
                    }
                    let nf = (gc + 1 + hw) as usize;
                    if bk.len() <= nf {
                        bk.resize(nf + 1, vec![]);
                    }
                    bk[nf].push((gc + 1, w));
                }
            }
            f += 1;
        };
        p *= ans as u64;
    }
    println!("{p}");
}
