fn main() {
    approx_ln(0.9, 20);
}

fn approx_ln(x: f64, k: u32) -> f64{
    let mut x1: f64 = x; // For Dimension 0 --> 1
    if x1 > 1.0 { x1 = 1.0 / x1}

    // !!!Fix: When x < 1 the power of two isnt calclated, because of ignoring negative sizes (2^-n)

    let sx: u32 = x as u32; // Gets the biggest power of 2 that is smaller than x
    let mut i: i32 = 0;
    if x > 1.0 {
        while sx >> i > 1 {
            i+=1;
        }
    } else {
        println!("sx: {}", sx << 1); // !!!Fix: I have to count the bits right of the decimal point, but cant vecahse sx is u32 and not a float
        while sx << i < 1 {
            i+=1;
        }
        i *= -1;
    } // --
    println!("i: {}", i);
    let x2: f64 = x / 2_f32.powi(i) as f64;  // For Dimension 1 --> 2
    println!("x1: {}", x1);
    println!("x2: {}", x2);
    // Errors
    let error1: f64 = (1.0 - x1).powi(k as i32 + 1) / x1;
    let error2: f64 = (x2 - 1.0).powi(k as i32 + 2) / (k + 2) as f64;
    println!("Error 1:{}", error1);
    println!("Error 2:{}", error2);
    return 1.0;
}