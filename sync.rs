#[test]
#[ignore]
fn attachment_latency() {
    unsafe extern "C" {
        fn set_trial(before: i32);
        fn submission_us() -> f64;
        fn waiting_us() -> f64;
    }
    use crate::frames::{Frames, Writer};
    use std::{
        io::{BufRead, BufReader, Write},
        process::{Command, Stdio},
        sync::Arc,
        time::Instant,
    };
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
    let mut log = std::fs::File::create(root.join("sync.csv")).unwrap();
    writeln!(
        log,
        "codec,run,mode,frame,pts_ms,total_us,decode_us,submit_us,wait_us"
    )
    .unwrap();
    for codec in ["h264", "hevc", "av1"] {
        let data = std::fs::read(root.join(format!("file-{codec}.mp4"))).unwrap();
        for (run, order) in ["012", "120", "201", "210", "102", "021"]
            .iter()
            .enumerate()
        {
            for mode in order.bytes() {
                unsafe { set_trial(i32::from(mode == b'1')) };
                let frames = Arc::new(Frames::create(1920, 1080).unwrap());
                let mut writer = Writer::open(&frames.path().unwrap()).unwrap();
                if mode != b'0' {
                    frames.accept_yuv();
                }
                let mut video = Video::open(std::io::Cursor::new(&data), false).unwrap();
                if mode != b'0' {
                    assert!(video.accelerate())
                }
                let mut presenter = hardware::Presenter::default();
                for i in 0..300 {
                    let start = Instant::now();
                    let Next::Picture(Some(pts)) = video.decode().unwrap() else {
                        panic!("{codec} {i}")
                    };
                    let decode = start.elapsed().as_secs_f64() * 1e6;
                    if mode == b'0' {
                        let mut rgba = vec![0; 1920 * 1080 * 4];
                        video.picture(&mut rgba, 1920, 1080).unwrap();
                        writer.write_timed(1920, 1080, pts, |out| out.copy_from_slice(&rgba));
                    } else {
                        let surface = video.surface().unwrap();
                        assert!(presenter.show(&surface, &mut writer, 1920, 1080, pts));
                    }
                    let elapsed = start.elapsed().as_secs_f64() * 1e6;
                    let ((), time) = frames
                        .take_video(|_, _, pixels, slot| {
                            if let Some(slot) = slot {
                                slot.offer(slot.index as u64 + 1);
                            }
                            if i >= 60 {
                                assert_eq!(pixels.is_empty(), mode != b'0');
                            }
                        })
                        .unwrap();
                    assert_eq!(time, pts);
                    if i >= 60 {
                        let (submit, wait) = if mode == b'0' {
                            (0., 0.)
                        } else {
                            unsafe { (submission_us(), waiting_us()) }
                        };
                        writeln!(log, "{codec},{run},{},{i},{pts},{elapsed:.2},{decode:.2},{submit:.2},{wait:.2}", mode as char)
                            .unwrap();
                    }
                }
                assert_eq!(video.decode().unwrap(), Next::End);
            }
        }
    }
    drop(targets.stdin.take());
    assert!(targets.wait().unwrap().success());
}
