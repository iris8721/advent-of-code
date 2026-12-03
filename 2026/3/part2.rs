fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let g: Vec<&[u8]> = s.lines().map(|l| l.trim().as_bytes()).filter(|l| !l.is_empty()).collect();
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let t = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && g[y as usize][x as usize] == b'#';
    let mut n = 0;
    for y in 0..h {
        for x in 0..w {
            if !t(x, y) {
                continue;
            }
            for a in 1..w {
                for b in 0..h {
                    if t(x + a, y + b) && t(x - b, y + a) && t(x + a - b, y + b + a) {
                        n += 1;
                    }
                }
            }
        }
    }
    println!("{n}");
}
