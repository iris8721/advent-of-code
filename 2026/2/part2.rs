fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut n = [0; 6];
    for c in s.trim().chars() {
        n["roygbv".find(c).unwrap()] += 1;
    }
    let (mut p, mut d) = (0, 0);
    for _ in 0..n.iter().sum::<usize>() {
        let k = (0..6).find(|&k| n[(p + 6 - k) % 6] > 0).unwrap();
        p = (p + 6 - k) % 6;
        n[p] -= 1;
        d += 6 - k;
    }
    println!("{d}");
}
