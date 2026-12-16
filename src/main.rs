mod plotter;

const START: f64 = 0.1;
const END: f64 = 10.0;
const STEP: f64 = 1e-5;
const ERROR: f64 = 1e-5;
fn main() {
    let mut x_elements: Vec<f64> = Vec::new();
    let mut y_elements: Vec<f64> = Vec::new();
    let mut y_elements_m1: Vec<f64> = Vec::new();
    let mut y_elements_m2: Vec<f64> = Vec::new();

    let mut count_1 = 0;
    let mut count_2 = 0;
    //let mut sum: f64 = 0.0;
    for i in 0..((END - START) / STEP).ceil() as i32 {
        let x = START + STEP * i as f64;
        x_elements.push(x);
        y_elements_m1.push(approx_ln_pre_method_1(x, ERROR));
        y_elements_m2.push(approx_ln_pre_method_2(x, ERROR));
        let (result, second) = approx_ln_pre(x, ERROR);
        y_elements.push(result);
        if second {
            count_2 += 1;
        } else {
            count_1 += 1;
        }
    }
    //println!("{}", sum);
    println!("Method 1: {}", count_1);
    println!("Method 2: {}", count_2);
    //plotter::plot(x_elements, y_elements_m1, Some(y_elements_m2)).unwrap();
    plotter::plot(x_elements, y_elements_m1, None).unwrap();
}
fn approx_ln_pre(x: f64, error: f64) -> (f64, bool) {
    //x1
    let mut x1: f64 = x; // For Dimension 0 --> 1
    if x1 > 1.0 { x1 = 1.0 / x1}

    //x2
    let mut sx: f64 = x; // Gets the biggest power of 2 that is smaller than x
    let mut i: i32 = 0;
    if x > 1.0 {
        while sx >= 2.0 {
            sx *= 0.5;
            i+=1;
        }
    } else {
        while sx < 1.0 {
            sx *= 2.0;
            i-=1;
        }
    } // --
    let x2: f64 = x / 2.0_f64.powi(i);  // For Dimension 1 --> 2

    //Error 1
    let mut k1: u32 = 0;
    let smaller_x1: f64 = 1.0 - x1;
    let mut cerror1: f64 = smaller_x1;
    let error1: f64 = error * x1;
    while cerror1 > error1 {
        cerror1 *= smaller_x1;
        k1 += 1;
    }
    
    //Error 2
    let mut k2: u32 = 0;
    let smaller_x2: f64 = x2 - 1.0;
    let mut cerror2: f64 = smaller_x2;
    while cerror2 / (k2 + 1) as f64 > error {
        cerror2 *= smaller_x2;
        k2 += 1;
    }
    if k2 != 0 {
        k2 -= 1;
    }

    if k2 > k1 {
        return (approx_ln(x1, k1), false); // For Dimension 0 --> 1
    } else {
        return (approx_ln(x2, k2), true); // For Dimension 1 --> 2
    }
}

fn approx_ln_pre_method_1(x: f64, error: f64) -> f64 {
    let mut x1: f64 = x; // For Dimension 0 --> 1
    if x1 > 1.0 { x1 = 1.0 / x1}

    //Error
    let mut k1: u32 = 0;
    let smaller_x1: f64 = 1.0 - x1;
    let mut cerror1: f64 = smaller_x1;
    let error1: f64 = error * x1;
    while cerror1 > error1 {
        cerror1 *= smaller_x1;
        k1 += 1;
    }

    return approx_ln(x1, k1); // For Dimension 0 --> 1
}
fn approx_ln_pre_method_2(x: f64, error: f64) -> f64 {
    let mut sx: f64 = x; // Gets the biggest power of 2 that is smaller than x
    let mut i: i32 = 0;
    if x > 1.0 {
        while sx >= 2.0 {
            sx *= 0.5;
            i+=1;
        }
    } else {
        while sx < 1.0 {
            sx *= 2.0;
            i-=1;
        }
    } // --
    let x2: f64 = x / 2.0_f64.powi(i);  // For Dimension 1 --> 2
    //Error
    let mut k2: u32 = 0;
    let smaller_x2: f64 = x2 - 1.0;
    let mut cerror2: f64 = smaller_x2;
    while cerror2 / (k2 + 1) as f64 > error {
        cerror2 *= smaller_x2;
        k2 += 1;
    }
    if k2 != 0 {
        k2 -= 1;
    }
    return approx_ln(x2, k2); // For Dimension 1 --> 2
}

fn approx_ln (x: f64, k: u32) -> f64 {
    let mut result: f64 = 0.0;
    let mut sign: i8 = 1;//(k % 2) as i8 * 2 - 1;
    let y = x - 1.0;
    for n in 0..k {
        //if n % 2 == 0 { sign = 1; } else {  sign= -1; }
        result += sign as f64 * y / (n as f64 + 1.0);
        result *= y;
        sign *= -1;
    }
    return result as f64;
}