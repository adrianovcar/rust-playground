pub fn power(base: u32, exp: u32) -> u32 {
    if exp == 0 {
        return 1; // Qualquer número elevado a 0 é 1
    }

    let mut result: u32 = 1;
    for _ in 0..exp {
        result *= base;
    }

    result
}

pub fn logarithm(base: u32, value: u32) -> u32 {
    if base == 0 || base == 1 || value == 0 {
        panic!("Base deve ser maior que 1 e valor deve ser maior que 0.");
    }

    let mut result = 0;
    let mut current_value = value;

    while current_value >= base {
        current_value /= base;
        result += 1;
    }

    result
}