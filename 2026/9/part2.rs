struct G {
    h: usize,
    w: usize,
    ok: Vec<bool>,
    n: usize,
}

impl G {
    fn eds(&self, i: usize) -> [Option<(usize, usize)>; 4] {
        let (r, c, w) = (i / self.w, i % self.w, self.w);
        let mut o = [None; 4];
        if r > 0 && self.ok[i - w] {
            o[0] = Some(((i - w) * 2 + 1, i - w));
        }
        if c + 1 < w && self.ok[i + 1] {
            o[1] = Some((i * 2, i + 1));
        }
        if r + 1 < self.h && self.ok[i + w] {
            o[2] = Some((i * 2 + 1, i + w));
        }
        if c > 0 && self.ok[i - 1] {
            o[3] = Some(((i - 1) * 2, i - 1));
        }
        o
    }

    fn walk(&self, e: &[u8], s: usize, mut f: impl FnMut(usize)) -> usize {
        let (mut p, mut a) = (usize::MAX, s);
        loop {
            f(a);
            let nx = self.eds(a).iter().flatten().copied().find(|&(k, b)| e[k] == 1 && b != p);
            match nx {
                Some((_, b)) if b != s => {
                    p = a;
                    a = b;
                }
                _ => return a,
            }
        }
    }

    fn prop(&self, e: &mut Vec<u8>) -> bool {
        loop {
            let mut ch = false;
            for i in 0..self.ok.len() {
                if !self.ok[i] {
                    continue;
                }
                let es: Vec<usize> = self.eds(i).iter().flatten().map(|x| x.0).collect();
                let on = es.iter().filter(|&&k| e[k] == 1).count();
                let un = es.iter().filter(|&&k| e[k] == 0).count();
                if on > 2 || on + un < 2 {
                    return false;
                }
                if un > 0 && (on == 2 || on + un == 2) {
                    let v = if on == 2 { 2 } else { 1 };
                    for &k in &es {
                        if e[k] == 0 {
                            e[k] = v;
                        }
                    }
                    ch = true;
                }
            }
            if ch {
                continue;
            }
            let deg = |i: usize| self.eds(i).iter().flatten().filter(|x| e[x.0] == 1).count();
            let tot = e.iter().filter(|&&v| v == 1).count();
            let mut seen = vec![false; self.ok.len()];
            let mut cut = vec![];
            for i in 0..self.ok.len() {
                if !self.ok[i] || seen[i] || deg(i) != 1 {
                    continue;
                }
                let j = self.walk(e, i, |a| seen[a] = true);
                for (k, b) in self.eds(i).iter().flatten().copied() {
                    if b == j && e[k] == 0 && tot + 1 != self.n {
                        cut.push(k);
                    }
                }
            }
            for i in 0..self.ok.len() {
                if self.ok[i] && !seen[i] && deg(i) == 2 {
                    let mut len = 0;
                    self.walk(e, i, |a| {
                        seen[a] = true;
                        len += 1
                    });
                    if len != self.n {
                        return false;
                    }
                }
            }
            if cut.is_empty() {
                return true;
            }
            for k in cut {
                e[k] = 2;
            }
        }
    }

    fn solve(&self, mut e: Vec<u8>) -> Option<Vec<u8>> {
        if !self.prop(&mut e) {
            return None;
        }
        let un: Vec<usize> = (0..self.ok.len()).filter(|&i| self.ok[i]).flat_map(|i| self.eds(i).iter().flatten().map(|x| x.0).collect::<Vec<_>>()).collect();
        let Some(k) = un.into_iter().find(|&k| e[k] == 0) else {
            return Some(e);
        };
        for v in [1, 2] {
            let mut f = e.clone();
            f[k] = v;
            if let Some(r) = self.solve(f) {
                return Some(r);
            }
        }
        None
    }
}

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let g: Vec<&[u8]> = s.lines().map(|l| l.trim().as_bytes()).filter(|l| !l.is_empty()).collect();
    let (h, w) = (g.len(), g[0].len());
    let cells: Vec<u8> = g.concat();
    let ok: Vec<bool> = cells.iter().map(|&c| c != b'#').collect();
    let n = ok.iter().filter(|&&b| b).count();
    let gr = G { h, w, ok, n };
    let sh = b"|-F7LJ";
    let cost = [2u64, 3, 5, 7, 11, 13];
    let con = [5u8, 10, 6, 12, 3, 9];
    let mut e = vec![0u8; h * w * 2];
    for i in 0..h * w {
        if let Some(p) = sh.iter().position(|&x| x == cells[i]) {
            for (d, x) in gr.eds(i).iter().copied().enumerate() {
                if let Some((k, _)) = x {
                    let v = if con[p] >> d & 1 == 1 { 1 } else { 2 };
                    if e[k] != 0 && e[k] != v {
                        panic!();
                    }
                    e[k] = v;
                }
            }
        }
    }
    let e = gr.solve(e).unwrap();
    let mut t = 0;
    for i in 0..h * w {
        if !gr.ok[i] {
            continue;
        }
        let m = gr.eds(i).iter().enumerate().fold(0u8, |m, (d, x)| match x {
            Some((k, _)) if e[*k] == 1 => m | 1 << d,
            _ => m,
        });
        let p = con.iter().position(|&c| c == m).unwrap();
        t += cost[p] * (1 + (i / w) as u64 + 1000 * (i % w) as u64);
    }
    println!("{t}");
}
