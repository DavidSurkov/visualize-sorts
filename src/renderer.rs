use std::io::{self, Write};

pub fn draw_vertical_bars(array: &[u32], highlights: (usize, usize)) {
    print!("\x1B[2J\x1B[H"); // Clear screen

    let max_val = *array.iter().max().unwrap_or(&0); // we copy the max value;

    // here we go through each line and render columns
    // line by line which is like ██  ██  ██  ██  ██ then \n and the again
    for current_row in (1..=max_val).rev() {
        print!("  "); // left padding

        for (col_idx, &val) in array.iter().enumerate() {
            let is_highlighted = col_idx == highlights.0 || col_idx == highlights.1;

            if val >= current_row {
                if is_highlighted {
                    print!("\x1B[31m██ \x1B[0m"); // Red block for selected bars
                } else {
                    print!("\x1B[36m██ \x1B[0m"); // Cyan block for normal bars
                }
            } else {
                // Empty space above shorter bars
                print!("   ");
            }
        }
        println!();
    }

    print!("  ");

    // nice ---------------
    for (idx, _) in array.iter().enumerate() {
        if idx == (array.len() - 1) {
            print!("--"); // one extra
            continue;
        }
        print!("---");
    }
    println!();

    print!("  ");

    // numbers below
    for (col_idx, &val) in array.iter().enumerate() {
        if col_idx == highlights.0 || col_idx == highlights.1 {
            print!("\x1B[31m{:02} \x1B[0m", val); // Red labels
        } else {
            print!("{:02} ", val);
        }
    }
    println!("\n");

    // sync the terminal buffer
    let _ = io::stdout().flush();
}
