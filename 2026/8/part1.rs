fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let v: Vec<&str> = s.lines().map(|l| l.split(": ").nth(1).unwrap().trim()).collect();
    let mut w: Vec<u8> = v[0].bytes().collect();
    let (st, ln): (usize, usize) = (v[1].parse().unwrap(), v[2].parse().unwrap());
    let mut n = 1;
    while w.len() < st + ln - 1 {
        let c: Vec<u8> = w[n - 1..2 * n - 1].iter().rev().cloned().collect();
        w.extend(c);
        n += 1;
    }
    println!("{}", String::from_utf8(w[st - 1..st - 1 + ln].to_vec()).unwrap());
}
