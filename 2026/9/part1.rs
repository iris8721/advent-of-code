fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let g: Vec<&[u8]> = s.lines().map(|l| l.trim().as_bytes()).filter(|l| !l.is_empty()).collect();
    let (h, w) = (g.len(), g[0].len());
    let sh = b"|-F7LJ";
    let cost = [2, 3, 5, 7, 11, 13];
    let con = [5u8, 10, 6, 12, 3, 9];
    let dd = [(-1i32, 0i32), (0, 1), (1, 0), (0, -1)];
    let mut d: Vec<Vec<u8>> = g
        .iter()
        .map(|r| r.iter().map(|&c| match c {
            b'#' => 0,
            b'.' => 63,
            _ => 1 << sh.iter().position(|&x| x == c).unwrap(),
        }).collect())
        .collect();
    let mut ch = true;
    while ch {
        ch = false;
        for r in 0..h {
            for c in 0..w {
                if d[r][c] == 0 {
                    continue;
                }
                let mut nd = 0;
                for k in 0..6 {
                    if d[r][c] >> k & 1 == 0 {
                        continue;
                    }
                    let ok = (0..4).all(|i| {
                        let want = con[k] >> i & 1;
                        let (y, x) = (r as i32 + dd[i].0, c as i32 + dd[i].1);
                        let n = if y < 0 || x < 0 || y >= h as i32 || x >= w as i32 { 0 } else { d[y as usize][x as usize] };
                        if n == 0 {
                            return want == 0;
                        }
                        (0..6).any(|j| n >> j & 1 == 1 && con[j] >> ((i + 2) % 4) & 1 == want)
                    });
                    if ok {
                        nd |= 1 << k;
                    }
                }
                if nd != d[r][c] {
                    d[r][c] = nd;
                    ch = true;
                }
            }
        }
    }
    let mut t = 0u64;
    for r in 0..h {
        for c in 0..w {
            let m = d[r][c];
            if m != 0 && m & (m - 1) == 0 {
                t += cost[m.trailing_zeros() as usize] * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    println!("{t}");
}
