static OLD: AtomicBool = AtomicBool::new(false);
static SAMPLES: Mutex<Vec<(u64, f64, bool)>> = Mutex::new(Vec::new());
fn sample(clock: Clock, pts: u64, prepared: bool) {
    let now = clock.at_ms as f64 * 1000.
        + clock
            .since
            .map_or(0., |start| start.elapsed().as_secs_f64() * 1e6);
    SAMPLES
        .lock()
        .unwrap()
        .push((pts, now - pts as f64 * 1000., prepared));
}
#[test]
#[ignore]
fn paced_attachments() {
    use std::{
        io::{BufRead, BufReader, Write},
        process::{Command, Stdio},
    };
    unsafe extern "C" {
        fn set_trial(before: i32);
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let mut targets = Command::new(root.join("targets.exe"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(targets.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    let mut log = File::create(root.join("paced.csv")).unwrap();
    writeln!(log, "codec,run,mode,pts_ms,late_us,prepared,shared").unwrap();
    for codec in ["h264", "hevc", "av1"] {
        for (run, mode) in "ABBA BAAB".replace(' ', "").chars().enumerate() {
            OLD.store(mode == 'A', Ordering::Relaxed);
            unsafe { set_trial(i32::from(mode == 'A')) };
            let frames = Arc::new(crate::frames::Frames::create(1920, 1080).unwrap());
            frames.accept_yuv();
            let writer = Writer::open(&frames.path().unwrap()).unwrap();
            let path = root.join(format!("file-{codec}.mp4"));
            let size = Some(path.metadata().unwrap().len());
            let job = Playing {
                path,
                size,
                width: 1920,
                height: 1080,
                sound: false,
                audio: false,
                speakers: None,
                volume: 1.,
            };
            let (tx, rx) = channel::channel();
            tx.send(Control::Downloaded { size }).unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let end = stop.clone();
            let player = std::thread::spawn(move || {
                play(job, writer, rx, &end, &mut |report| {
                    if report == Report::Finished {
                        end.store(true, Ordering::Relaxed)
                    }
                })
            });
            let mut received = std::collections::HashMap::new();
            let due = Instant::now() + Duration::from_secs(15);
            loop {
                if let Some((empty, time)) = frames.take_video(|_, _, p, slot| {
                    if let Some(s) = slot {
                        s.offer(s.index as u64 + 1);
                    }
                    p.is_empty()
                }) {
                    received.insert(time, empty);
                }
                if player.is_finished() {
                    break;
                }
                assert!(Instant::now() < due);
                std::thread::sleep(Duration::from_millis(1));
            }
            player.join().unwrap().unwrap();
            drop(tx);
            let mut samples = SAMPLES.lock().unwrap();
            assert!(samples.len() > 240, "{codec} {mode} {}", samples.len());
            for (pts, late, prepared) in samples.drain(..) {
                writeln!(
                    log,
                    "{codec},{run},{mode},{pts},{late:.2},{prepared},{}",
                    received
                        .get(&pts)
                        .map_or("miss", |&shared| if shared { "yes" } else { "no" })
                )
                .unwrap();
            }
        }
    }
    drop(targets.stdin.take());
    assert!(targets.wait().unwrap().success());
}
