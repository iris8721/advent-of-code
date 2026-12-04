fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut n = 0;
    for l in s.lines().map(|l| l.trim().as_bytes()).filter(|l| !l.is_empty()) {
        n += (1..=l.len())
            .find(|&p| {
                (0..p).all(|r| {
                    let mut k = b'?';
                    l[r..].iter().step_by(p).all(|&c| {
                        if k == b'?' {
                            k = c;
                        }
                        c == b'?' || c == k
                    })
                })
            })
            .unwrap();
    }
    println!("{n}");
}
