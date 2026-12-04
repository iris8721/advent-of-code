fn main() {
    let s: Vec<u8> = std::fs::read("input.txt").unwrap().into_iter().filter(|c| !c.is_ascii_whitespace()).collect();
    let mut k = vec![b'?'; s.len()];
    for p in 1..=s.len() {
        k[..p].fill(b'?');
        if s.iter().enumerate().all(|(i, &c)| {
            let x = &mut k[i % p];
            if *x == b'?' {
                *x = c;
            }
            c == b'?' || c == *x
        }) {
            println!("{p}");
            return;
        }
    }
}
