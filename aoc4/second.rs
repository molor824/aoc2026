fn main() {
    let mut input = std::fs::read("input").unwrap();
    input.retain(|x| *x != b'\n' && *x != b'\r');

    let mut instructions = 1;
    let mut pattern = Vec::with_capacity(input.len());
    'outer: while instructions < input.len() {
        pattern.extend(&input[0..instructions]);
        'inner: {
            for i in instructions..input.len() {
                let pattern_i = i % instructions;
                if pattern[pattern_i] == b'?' {
                    pattern[pattern_i] = input[i];
                } else if input[i] != b'?' && input[i] != pattern[pattern_i] {
                    break 'inner;
                }
            }
            break 'outer;
        }

        instructions += 1;
        pattern.clear();
    }
    println!("{instructions}");
}
