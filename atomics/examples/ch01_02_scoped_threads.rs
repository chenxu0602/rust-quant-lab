use std::thread;

fn main() {
    let prices = vec![100.0, 101.0, 102.0, 103.0];

    thread::scope(|s| {
        s.spawn(|| {
            let sum: f64 = prices.iter().sum();

            println!("Sum = {sum}");
        });

        s.spawn(|| {
            let mean = prices.iter().sum::<f64>()
                / prices.len() as f64;

            println!("Mean = {mean}");
        });
    });

    println!("Prices = {prices:?}");
}
