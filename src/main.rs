use std::io;

fn main() {
    let mut w = String::new();
    let mut b = String::new();

    println!("Enter the value for the weight: ");
    io::stdin().read_line(&mut w).expect("failed to read");

    println!("Enter the value for the bias: ");
    io::stdin().read_line(&mut b).expect("failed to read");

    let w_true: f32 = w.trim().parse().expect("Not a number");
    let b_true: f32 = b.trim().parse().expect("Not a number");

    let mut n = String::new();
    println!("Enter the number of values you'd like to give: ");
    io::stdin().read_line(&mut n).expect("failed to read");

    let n: usize = n.trim().parse().expect("Not a number");

    if n == 0 {
        panic!("Number of values must be > 0");
    }

    let mut vals: Vec<f32> = Vec::with_capacity(n);
    for i in 0..n {
        let mut temp = String::new();
        println!("Enter value {}", i);
        io::stdin().read_line(&mut temp).expect("failed to read");
        let temp: f32 = temp.trim().parse().expect("Not a number");
        vals.push(temp);
    }

    let actual_vals: Vec<f32> = vals.iter().map(|x| w_true * x + b_true).collect();

    let mut w: f32 = 0.0;
    let mut b: f32 = 0.0;

    println!("Initial machine w: {}, b: {}", w, b);

    let mut lr = String::new();
    println!("Enter the learning rate: ");
    io::stdin().read_line(&mut lr).expect("failed to read");

    let lr: f32 = lr.trim().parse().expect("Not a number");

    let n_f = n as f32;

    for _ in 0..10000 {
        let mut dw = 0.0;
        let mut db = 0.0;

        for i in 0..n {
            let y_hat = w * vals[i] + b;
            let error = actual_vals[i] - y_hat;

            dw += -2.0 * vals[i] * error;
            db += -2.0 * error;
        }

        w -= lr * dw / n_f;
        b -= lr * db / n_f;

        if w.is_nan() || b.is_nan() {
            panic!("NaN detected — try a smaller learning rate");
        }
    }

    println!("Machine's w: {} and b: {} after training", w, b);
}
