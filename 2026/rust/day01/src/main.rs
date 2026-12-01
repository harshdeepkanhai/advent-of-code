fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let id: u64 = line.parse().unwrap();
        println!("{}", id);
    }
}
