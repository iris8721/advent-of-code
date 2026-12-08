fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let v: Vec<&str> = s.lines().map(|l| l.split(": ").nth(1).unwrap().trim()).collect();
    let w = v[0].as_bytes();
    let l = w.len() as u64;
    let st: u64 = v[1].parse::<u64>().unwrap() + 100000000000000;
    let ln: u64 = v[2].parse().unwrap();
    let mut out = String::new();
    for mut p in st - 1..st - 1 + ln {
        while p >= l {
            let (mut lo, mut hi) = (1u64, 1 << 32);
            while lo < hi {
                let m = (lo + hi + 1) / 2;
                if l + m * (m - 1) / 2 <= p {
                    lo = m;
                } else {
                    hi = m - 1;
                }
            }
            p = 2 * lo - 2 - (p - l - lo * (lo - 1) / 2);
        }
        out.push(w[p as usize] as char);
    }
    println!("{out}");
}
