use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("input.txt").unwrap();
    let reader = BufReader::new(file);

    let mut position: i16 = 50;
    let mut zero_count = 0;
    let mut dur_count: u32 = 0;

    for line in reader.lines() {
        let line = line.unwrap();
        let chars: Vec<char> = line.chars().collect();

        let mut sum: u32;

        if chars.len() > 3 {
            sum = chars[3].to_digit(10).unwrap();
            sum += (chars[2].to_digit(10).unwrap() * 10);
            sum += (chars[1].to_digit(10).unwrap() * 100);
        } else if chars.len() > 2 {
            sum = chars[2].to_digit(10).unwrap();
            sum += (chars[1].to_digit(10).unwrap() * 10);
        } else {
            sum = chars[1].to_digit(10).unwrap();
        }

        let total: i16;

        if chars[0] == 'R' {
            total = position + sum as i16;
        } else  {
            total = position - sum as i16;
        }

        if total >= 100 {
            dur_count += (total / 100) as u32;
        } else if total <= 0 {
            dur_count += ((total / 100).abs() + 1) as u32;

            if position == 0 {
                dur_count -= 1;
            }
        }

        position = (total) % 100;
        if position < 0 {
            position = 100 + (total) % 100;
        }

        if position == 0 {
            zero_count += 1;
        }
    }


    println!("\n\n###################\n\nZero Count: {}\nDuring Count: {}\n\n###################", zero_count, dur_count);
}
