fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let mut a: i128 = 2026;
    for l in s.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() < 5 {
            continue;
        }
        if w.len() > 5 {
            let y: i128 = w[8].parse().unwrap();
            if (w[7] == "<" && a >= y) || (w[7] == ">" && a <= y) {
                continue;
            }
        }
        a = if w[2] == "acc" { a + w[4].parse::<i128>().unwrap() } else { w[2].parse::<i128>().unwrap() - a };
    }
    println!("{a}");
}
