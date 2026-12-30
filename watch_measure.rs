use std::{fs, time::Instant};
use yapfast_core::{decode::Decoder, yapfast_discord::rtp::Codec};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn GetProcessTimes(p: isize, c: *mut u64, e: *mut u64, k: *mut u64, u: *mut u64) -> i32;
}

fn cpu() -> u64 {
    let (mut c, mut e, mut k, mut u) = (0, 0, 0, 0);
    // SAFETY: current process handle and four writable FILETIME-sized values.
    unsafe {
        assert_ne!(
            GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u),
            0
        )
    };
    k + u
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let codec = match path.split('.').next_back().unwrap() {
        "h264" => Codec::H264,
        "hevc" => Codec::H265,
        "obu" => Codec::Av1,
        _ => panic!(),
    };
    let data = fs::read(&path).unwrap();
    let mut rest = &data[..];
    let sizes = fs::read_to_string(format!("{path}.sizes")).unwrap();
    let units: Vec<_> = sizes
        .lines()
        .map(|n| {
            let (unit, tail) = rest.split_at(n.parse().unwrap());
            rest = tail;
            unit
        })
        .collect();
    assert!(rest.is_empty());
    assert_eq!(units.len(), 240);
    let mut d = Decoder::on_gpu(codec).unwrap();
    let mut pass = || {
        for unit in &units {
            let p = d.decode(unit).unwrap().expect("missing picture");
            assert_eq!((p.width, p.height), (1920, 1080));
            std::hint::black_box(p.i420());
        }
    };
    pass();
    if std::env::args().nth(2).as_deref() == Some("paced") {
        let mut slow = 0;
        let mut times = Vec::with_capacity(480);
        let begin = cpu();
        let start = Instant::now();
        for (i, unit) in units.iter().cycle().take(480).enumerate() {
            let due = std::time::Duration::from_secs_f64(i as f64 / 60.);
            if let Some(wait) = due.checked_sub(start.elapsed()) {
                std::thread::sleep(wait);
            }
            let t = Instant::now();
            let p = d.decode(unit).unwrap().expect("missing picture");
            assert_eq!((p.width, p.height), (1920, 1080));
            std::hint::black_box(p.i420());
            let us = t.elapsed().as_micros();
            times.push(us);
            if us > 16666 { slow += 1; }
        }
        let elapsed = (cpu() - begin) as f64 / 10000.;
        let wall = start.elapsed().as_secs_f64();
        times.sort_unstable();
        println!("{codec:?},{},{:.3},{},{},{:.3}", d.engine(), elapsed / wall / 10., times[455], slow, wall);
        return;
    }
    let start = Instant::now();
    let begin = cpu();
    for _ in 0..10 {
        pass();
    }
    let elapsed = (cpu() - begin) as f64 / 10000.;
    let wall = start.elapsed().as_secs_f64();
    println!(
        "{codec:?},{},{:.5},{:.2}",
        d.engine(),
        elapsed / 2400.,
        2400. / wall
    );
}
