pub fn multiply(a: u32, b: u32) -> u32 {
    a * b
}

pub fn rate(a: u32, b: u32) -> f32 {
    if b == 0 {
        panic!("Divisão por zero não é permitida.");
    }
    a as f32 / b as f32
}