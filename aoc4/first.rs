use std::fs;
use std::io;
use std::io::BufRead;

fn main() {
    let input_file = fs::File::open("input").unwrap();
    let reader = io::BufReader::new(input_file);
    let mut total_insts = 0;

    for line in reader.lines() {
        let mut line = line.unwrap().into_bytes();
        line.retain(|&b| b != b'\n' && b != b'\r');

        let mut pattern = Vec::with_capacity(line.len());
        let mut insts = 1;
        'outer: while insts < line.len() {
            pattern.clear();
            pattern.extend(&line[0..insts]);

            'inner: {
                for i in insts..line.len() {
                    let pattern_i = i % insts;
                    if pattern[pattern_i] == b'?' {
                        pattern[pattern_i] = line[i];
                    } else if line[i] != b'?' && line[i] != pattern[pattern_i] {
                        break 'inner;
                    }
                }
                break 'outer;
            }
            insts += 1;
        }
        total_insts += insts;
    }

    println!("{total_insts}");
}
