use crate::config;

pub fn count_leading_tabs(line: &str) -> i8 {
    let mut count = 0;
    let mut space_count = 0.0;
    for c in line.chars() {
        match c {
            '\t' => count += 1,
            ' ' => {
                space_count += 1.0;
                if space_count == (config::TAB_WIDTH - 1.0) {
                    count += 1;
                    space_count = 0.0;
                }
            }
            _ => break,
        };
    }
    count
}
