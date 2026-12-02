fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let (mut p, mut d) = (0, 0);
    for c in s.trim().chars() {
        let t = "roygbv".find(c).unwrap();
        d += (t + 5 - p) % 6 + 1;
        p = t;
    }
    println!("{d}");
}
