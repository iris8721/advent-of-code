use std::collections::VecDeque;

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap().replace('\r', "");
    let mut p = 1u64;
    for b in s.trim().split("\n\n") {
        let g: Vec<&[u8]> = b.lines().map(|l| l.as_bytes()).collect();
        let mut t = 0;
        for r in 0..g.len() {
            for c in 0..g[0].len() {
                if g[r][c] != b'@' {
                    continue;
                }
                let mut d = vec![vec![u64::MAX; g[0].len()]; g.len()];
                d[r][c] = 0;
                let mut q = VecDeque::from([(r, c)]);
                while let Some((y, x)) = q.pop_front() {
                    if g[y][x] == b'S' {
                        t += d[y][x];
                        break;
                    }
                    for (ny, nx) in [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)] {
                        if g[ny][nx] != b'#' && d[ny][nx] == u64::MAX {
                            d[ny][nx] = d[y][x] + 1;
                            q.push_back((ny, nx));
                        }
                    }
                }
            }
        }
        p *= t;
    }
    println!("{p}");
}
