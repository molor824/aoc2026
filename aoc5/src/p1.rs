pub fn solve(mut input: &str) -> u32 {
    let mut commands = vec![];
    while let Some((next, cmd)) = command(input) {
        input = next;
        commands.push(cmd);
    }

    let mut unique_nums = Vec::with_capacity(10000);
    let mut cmds = [0, 0, 0];

    while cmds[0] < commands.len() {
        if first_valid(commands[cmds[0]]) {
            // interpret
            let n1 = interpret(0, commands[cmds[0]]);
            let n2 = interpret(n1, commands[cmds[1]]);
            let n3 = interpret(n2, commands[cmds[2]]);
            insert_unique(&mut unique_nums, n1);
            insert_unique(&mut unique_nums, n2);
            insert_unique(&mut unique_nums, n3);
        }

        // increment/update
        cmds[2] += 1;
        if cmds[2] >= commands.len() {
            cmds[2] = 0;
            cmds[1] += 1;
        }
        if cmds[1] >= commands.len() {
            cmds[1] = 0;
            cmds[0] += 1;
        }
    }

    unique_sum(&unique_nums)
}

pub fn insert_unique(vec: &mut Vec<bool>, num: u32) -> bool {
    let b = match vec.get_mut(num as usize) {
        Some(b) => b,
        None => {
            vec.resize(num as usize + 1, false);
            &mut vec[num as usize]
        }
    };
    !std::mem::replace(b, true)
}

pub fn unique_sum(unique: &[bool]) -> u32 {
    unique
        .iter()
        .enumerate()
        .filter(|(_, b)| **b)
        .map(|(i, _)| i as u32)
        .sum()
}

pub fn first_valid(command: Command) -> bool {
    matches!(command, Command::Append(..) | Command::Replace(0, ..))
}

pub fn interpret(mut num: u32, command: Command) -> u32 {
    match command {
        Command::Append(a) => num * 10 + a,
        Command::Replace(a, b) if a == 0 && num == 0 => b,
        Command::Replace(a, b) => {
            let mut scale = 1;
            while scale <= num {
                let digit = num / scale % 10;
                if digit == a {
                    num = num - a * scale + b * scale;
                }
                scale *= 10;
            }
            num
        }
        Command::Divide(a) => num / a,
        Command::Multiply(a) => num * a,
        Command::Oct => {
            let mut oct_num = 0;
            let mut scale = 1;
            while num > 0 {
                let d = num % 8;
                oct_num += d * scale;
                scale *= 10;
                num /= 8;
            }
            oct_num
        }
        Command::Bksp if num != 0 => num / 10,
        Command::Bksp => 0,
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn anych(input: &str) -> Option<(&str, char)> {
    let ch = input.chars().next()?;
    Some((&input[ch.len_utf8()..], ch))
}
fn skip(input: &str) -> &str {
    let Some((next, ch)) = anych(input) else {
        return input;
    };
    if ch.is_whitespace() {
        skip(next)
    } else {
        input
    }
}
fn eqch(input: &str, compare: char) -> Option<&str> {
    if input.starts_with(compare) {
        Some(&input[compare.len_utf8()..])
    } else {
        None
    }
}
fn eqstr<'a>(input: &'a str, compare: &str) -> Option<&'a str> {
    if input.starts_with(compare) {
        Some(&input[compare.len()..])
    } else {
        None
    }
}
fn append(mut input: &str) -> Option<(&str, u32)> {
    let mut num = None;
    while let Some((next, ch)) = anych(input) {
        if let Some(d) = ch.to_digit(10) {
            num = Some(num.unwrap_or_default() * 10 + d);
            input = next;
        } else {
            break;
        }
    }
    num.map(|n| (input, n))
}
fn multiply(input: &str) -> Option<(&str, u32)> {
    append(eqch(input, '*')?)
}
fn divide(input: &str) -> Option<(&str, u32)> {
    append(eqch(input, '/')?)
}
fn replace(input: &str) -> Option<(&str, u32, u32)> {
    let (next, first) = append(input)?;
    let next = eqstr(next, "->")?;
    let (next, second) = append(next)?;
    Some((next, first, second))
}
pub fn command(input: &str) -> Option<(&str, Command)> {
    let next = eqch(skip(input), '[')?;
    let (next, cmd) = if let Some((next, a, b)) = replace(next) {
        (next, Command::Replace(a, b))
    } else if let Some((next, a)) = append(next) {
        (next, Command::Append(a))
    } else if let Some((next, a)) = multiply(next) {
        (next, Command::Multiply(a))
    } else if let Some((next, a)) = divide(next) {
        (next, Command::Divide(a))
    } else if let Some(next) = eqstr(next, "oct") {
        (next, Command::Oct)
    } else if let Some(next) = eqstr(next, "bksp") {
        (next, Command::Bksp)
    } else {
        return None;
    };
    let next = eqch(next, ']')?;
    Some((next, cmd))
}
