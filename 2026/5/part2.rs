fn press(b: &str, v: u128) -> u128 {
    let s = v.to_string();
    if b == "oct" {
        format!("{v:o}").parse().unwrap()
    } else if b == "bksp" {
        v / 10
    } else if let Some(a) = b.strip_prefix('*') {
        v * a.parse::<u128>().unwrap()
    } else if let Some(a) = b.strip_prefix('/') {
        v / a.parse::<u128>().unwrap()
    } else if let Some((a, c)) = b.split_once("->") {
        s.replace(a, c).parse().unwrap()
    } else if v == 0 {
        b.parse().unwrap()
    } else {
        (s + b).parse().unwrap()
    }
}

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let bs: Vec<&str> = s.split_whitespace().map(|b| &b[1..b.len() - 1]).collect();
    let mut seen = vec![false; 10000];
    seen[0] = true;
    let mut st = vec![0u128];
    while let Some(v) = st.pop() {
        for b in &bs {
            let w = press(b, v);
            if w < 10000 && !seen[w as usize] {
                seen[w as usize] = true;
                st.push(w);
            }
        }
    }
    println!("{}", (0..10000).filter(|&i| seen[i]).sum::<usize>());
}
