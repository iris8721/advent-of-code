fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let g: Vec<&[u8]> = s.lines().map(|l| l.trim().as_bytes()).filter(|l| !l.is_empty()).collect();
    let (h, w) = (g.len(), g[0].len());
    let t = |r: usize, c: usize| g[r][c] == b'#';
    let mut n = 0;
    for r in 0..h {
        for c in 0..w {
            if !t(r, c) {
                continue;
            }
            for k in 1..(h - r).min(w - c) {
                if t(r, c + k) && t(r + k, c) && t(r + k, c + k) {
                    n += 1;
                }
            }
        }
    }
    println!("{n}");
}
