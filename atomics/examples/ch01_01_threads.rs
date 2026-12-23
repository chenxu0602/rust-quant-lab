use std::thread;

fn main() {
    let t1 = thread::spawn(|| {
        println!("Hello from thread 1");
    });

    let t2 = thread::spawn(|| {
        println!("Hello from thread 2");
    });

    println!("Hello from main thread");

    t1.join().unwrap();
    t2.join().unwrap();
}
