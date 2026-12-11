use crate::p1;

pub fn solve(mut input: &str) -> u32 {
    let mut commands = vec![];
    while let Some((next, cmd)) = p1::command(input) {
        input = next;
        commands.push(cmd);
    }

    let mut uniques = Vec::with_capacity(10000);

    fn interpret(num: u32, commands: &Vec<p1::Command>, uniques: &mut Vec<bool>) {
        for cmd in commands {
            let n = p1::interpret(num, *cmd);
            if n <= 9999 && p1::insert_unique(uniques, n) {
                interpret(n, commands, uniques);
            }
        }
    }

    interpret(0, &commands, &mut uniques);

    p1::unique_sum(&uniques)
}
