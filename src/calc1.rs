pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

pub fn subtract(a: u32, b: u32) -> u32 {
    if a < b {
        0
    } else {
        a - b
    }
}