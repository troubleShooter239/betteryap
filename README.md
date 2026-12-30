# Go Live on Windows

Baseline `fdb8d756f6c29da6d6ff6fbf7f720814ae1667a2`, compared with `dcdc39cafce52a2396179afc6834dc7ca2a48bca` on Windows 11 x64 build 26300, Ryzen 7 7800X3D, RTX 4080 SUPER, driver 621.47, rustc 1.100.1. These are decoder measurements using local video, with no live service or account.

## Reproduce

1. In a Developer PowerShell with the project's Windows build prerequisites, use a separate checkout for each revision. Copy [watch_measure.rs](watch_measure.rs) to `crates/yapfast-core/examples/watch_measure.rs` in each checkout. Create the examples directory if needed.
2. From each checkout run `cargo build --locked --profile measure -p yapfast-core --example watch_measure`. Copy the two `target/measure/examples/watch_measure.exe` binaries to `target/before.exe` and `target/after.exe` under one working directory.
3. From that directory run [inputs.ps1](inputs.ps1) once with ffmpeg and ffprobe on PATH. This run used FFmpeg N-129398-gbfce5ca571-20261129. The three files contain 240 frames of testsrc2 at 1920×1080 and 60 fps, 8-bit 4:2:0, encoded with NVENC preset p4 at 8 Mbit/s, GOP 120, no B frames. Both binaries use the exact same files. Encoder versions and hardware may change the bytes.
4. With builds stopped, run [measure.ps1](measure.ps1) and [paced.ps1](paced.ps1) sequentially from that directory. Each launches a fresh process per codec and revision, alternating the order across trials. No process is reused across codecs. Report the median of each metric by codec and revision.

Both binaries call `Decoder::on_gpu`. The baseline uses FFmpeg for H.264 and HEVC and dav1d for AV1. The scripts fail if the new binary finishes without D3D11VA. The harness requires one full-size output per input. Both runs exclude file I/O, initialization and one warmup pass of 240 frames. D3D11VA includes the readback into system memory. No scaling, RGB conversion, compositing, networking or audio is timed.

- [paced.csv](paced.csv) has three trials per combination. Each feeds 480 frames at nominal 60 Hz with a sleep until each deadline. CPU is process kernel plus user time from GetProcessTimes divided by wall time, with one logical processor at 100%. The p95 column is the 456th of 480 sorted decode durations in microseconds, excluding sleeps. The slow count measures decode calls over 16.67 ms, not dropped frames. Sleep jitter is possible.
- [results.csv](results.csv) has five trials per combination. Each decodes 2,400 frames as fast as possible. CPU ms per frame includes all process threads. Throughput is decoded frames per wall second and is not display FPS.

## Settings screenshots

Append [screenshot.rs](screenshot.rs) to `crates/yapfast-iced/src/tests/settings.rs` in each checkout, set `$env:WATCH_SCREENSHOT` to an absolute PNG output path and run `cargo test --locked --profile fast -p yapfast-iced --lib capture_watch_settings`. The test renders the preview Voice settings in iced's simulator and captures the same area around the GPU encoding row. No account data is used.
