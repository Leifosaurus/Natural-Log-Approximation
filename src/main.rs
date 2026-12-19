mod plotter;

use std::cmp::min;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Instant;

const LN2: f64 = 0.69314718055994530941723212145818;
const START: f64 = 0.1;
const END: f64 = 10.0;
const STEP: f64 = 1e-5;
const BATCHSIZE: usize = 5e3 as usize;
const ERROR: f64 = 1e-5;
fn main() {
    let count =((END - START) / STEP).ceil() as i32;
    let batches: f32 = count as f32 / BATCHSIZE as f32;
    println!("Batches: {}", batches);
    let mut x_elements: Vec<f64> = Vec::new();
    let mut y_elements: Vec<f64> = Vec::new();
    let mut y_elements_m1: Vec<f64> = Vec::new();
    let mut y_elements_m2: Vec<f64> = Vec::new();
    for i in 0..((END - START) / STEP).ceil() as i32 {
        let x = START + STEP * i as f64;
        x_elements.push(x);
    }
    //Method 1
    println!("Started Method 1");
    let now_m1 = Instant::now();
    let (tx, rx): (mpsc::Sender<f64>, mpsc::Receiver<f64>) = mpsc::channel();
    let mut x_elements_m1 = x_elements.clone();
    for _ in 0..batches.ceil() as i32 {
        let batch_m1: Vec<f64> = x_elements_m1.drain(..BATCHSIZE.min(x_elements_m1.len())).collect();
        let tx_clone = tx.clone();
        thread::spawn(move || {
            //println!("Thread {}: Started", i);
            for x in batch_m1 {
                let result = approx_ln_pre_method_1(x, ERROR);
                tx_clone.send(result).unwrap();
            }
            //println!("Thread {}: Finished", i);
        });
    }
    println!("Started Threads: {:?}", now_m1.elapsed());
    drop(tx);
    for _ in 0..count as i32 {
        let result = rx.recv().unwrap();;
        y_elements_m1.push(result);
    }
    drop(rx);
    println!("Finished Threads: {:?}", now_m1.elapsed());
    y_elements_m1.sort_by(f64::total_cmp);
    let elapsed_m1 = now_m1.elapsed();
    println!("Finished Method 1 with {:?}", elapsed_m1);
    //Method 2
    println!("Started Method 2");
    let now_m2 = Instant::now();
    for i in 0..count as i32 {
        let x = START + STEP * i as f64;
        y_elements_m2.push(approx_ln_pre_method_2(x, ERROR));
    }
    let elapsed_m2 = now_m2.elapsed();
    println!("Finished Method 2 with {:?}", elapsed_m2);
    //Method Hybrid
    println!("Started Method Hybrid");
    let now = Instant::now();
    for i in 0..count as i32 {
        let x = START + STEP * i as f64;
        y_elements.push(approx_ln_pre(x, ERROR));
    }
    let elapsed = now.elapsed();
    println!("Finished Method Hybrid with {:?}", elapsed);

    plotter::plot(x_elements, y_elements_m1, None).unwrap();
}
fn approx_ln_pre(x: f64, error: f64) -> f64 {
    //x1
    let mut x1: f64 = x; // For Dimension 0 --> 1
    let mut changed = false;
    if x1 > 1.0 { x1 = 1.0 / x1; changed = true;}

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
        if changed { // For Dimension 0 --> 1
            return -approx_ln(x1, k1); // transformed
        } else {
            return approx_ln(x1, k1); // untransformed
        }
    } else {
        return approx_ln(x2, k2) + i as f64 * LN2; // For Dimension 1 --> 2
    }
}

fn approx_ln_pre_method_1(x: f64, error: f64) -> f64 {
    let mut x1: f64 = x; // For Dimension 0 --> 1
    let mut changed = false;
    if x1 > 1.0 { x1 = 1.0 / x1; changed = true;}

    //Error
    let mut k1: u32 = 0;
    let smaller_x1: f64 = 1.0 - x1;
    let mut cerror1: f64 = smaller_x1;
    let error1: f64 = error * x1;
    while cerror1 > error1 {
        cerror1 *= smaller_x1;
        k1 += 1;
    }
    if changed {
        return -approx_ln(x1, k1); // transformed
    } else {
        return approx_ln(x1, k1); // untransformed
    }
    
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
    return approx_ln(x2, k2) + i as f64 * LN2; // For Dimension 1 --> 2
}

fn approx_ln (x: f64, k: u32) -> f64 {
    let mut result: f64 = 0.0;
    let mut sign: i8 = 1;//(k % 2) as i8 * 2 - 1;
    let y = x - 1.0;
    let mut ypow = y;
    for n in 0..k {
        //if n % 2 == 0 { sign = 1; } else {  sign= -1; }
        result += sign as f64 * ypow / (n as f64 + 1.0);
        ypow *= y;
        sign *= -1;
    }
    return result as f64;
}