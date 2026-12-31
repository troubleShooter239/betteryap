use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
fn main() {
    let (_tx, rx) = mpsc::channel::<()>();
    for i in 0..2 {
        let mut v = vec![];
        for _ in 0..60 {
            let d = Duration::from_millis(5);
            let start = Instant::now();
            if i == 0 {
                let _ = rx.recv_timeout(d);
            } else {
                thread::sleep(d);
            }
            v.push((start.elapsed() - d).as_micros());
        }
        v.sort();
        println!("{} p50 {} p95 {}", i, v[29], v[56]);
    }
}
