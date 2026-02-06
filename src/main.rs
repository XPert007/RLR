use core::f32;
use std::io;
fn main() {
    let mut w = String::new();
    let mut b = String::new();
    println!("Enter the value for the weight: ");
    io::stdin().read_line(&mut w).expect("failed to read");
    println!("Enter the value for the bias: ");
    io::stdin().read_line(&mut b).expect("failed to read");
    let mut n = String::new();
    println!("Enter the the number of values you'd like to give: ");
    io::stdin().read_line(&mut n).expect("failed to read");
    let w: f32 = w.trim().parse().expect("Not a number");
    let b: f32 = b.trim().parse().expect("Not a number");
    let n: i32 = n.trim().parse().expect("not a number");
    let mut vals = Vec::new();
    for i in 0..n {
        let mut temp = String::new();
        println!("Enter value {}", i);
        io::stdin().read_line(&mut temp).expect("Not a number");
        let temp: f32 = temp.trim().parse().expect("Not a number");
        vals.push(temp);
    }
    let actual_vals: Vec<f32> = vals.iter().map(|z| z * w + b).collect();
    let mut w: f32 = 0.0;
    let mut b: f32 = 0.0;
    let lr = 0.01;
    let n = vals.iter().len() as f32;
    for _ in 1..1000 {
        let mut dw: f32 = 0.0;
        let mut db: f32 = 0.0;
        for i in 0..vals.iter().len() {
            let y_hat: f32 = w * vals[i] + b;
            let error: f32 = actual_vals[i] - y_hat;
            dw += -2.0 * vals[i] * error;
            db += -2.0 * error;
        }
        w -= lr * dw / n;
        b -= lr * db / n;
    }
}
