# Windows Go Live readback retest

Compare three binaries on the same host as the initial test below. All binaries use the same `watch_measure.rs`, Cargo's `measure` profile and the original input files. Build each revision as shown below, keeping them as `target/before.exe` (software, fdb8d756f), `target/after.exe` (first D3D11VA, dcdc39caf) and `target/opt.exe` (mapped staging texture, 4468c3d719c93f3c37d9267f3c5de34acb316e60). Use the same working directory for the commands below. Stop builds before timing. All files in this branch can be placed in `target/evidence` under the checkout.

- Run `./target/evidence/retest.ps1`. [Paced data](retest-paced.csv) uses all six orders of the three revisions once per codec, each with 240 warmup frames and 480 timed calls. [Unpaced data](retest-unpaced.csv) uses the first five orders with 240 warmup frames and 2,400 timed calls. Take the median of each column across trials. The scripts reject unexpected software fallback. GetProcessTimes can undercount very short bursts of CPU work between sleeps. A zero CPU sample does not mean the decoder never ran. The GPU also had background activity, so individual p95 results vary.
- For the extra Windows checks, use Developer PowerShell in the optimized checkout with the optimized FFmpeg archive built last. The scripts use clang-cl /O2 and the same static archive as the benchmark.
- `./target/evidence/check_pixels.ps1` compares every visible Y and interleaved UV byte against FFmpeg's av_hwframe_transfer_data on the same decoded surface. See [the log](verify.log).
- `./target/evidence/retest_readback.ps1` inserts a switch into a temporary copy of the native decoder. In the same process and decoder it alternates the original transfer and the mapped readback in ABBA blocks, reversing the order every 240 frames. After 240 warmup frames it submits 1,920 frames per codec at nominal 60 Hz. Each input frame is tested four times per method. [Per-frame timings](paired.csv) cover decode and decode plus reading all visible rows into a contiguous NV12 buffer. Use nearest-rank p95 over the 960 samples per method per codec. Codec numbers 0, 1, 2 are H.264, HEVC, AV1. This isolates the readback change under similar background load. The decoder and GPU state are shared, so compare it separately from the independent-process runs.

## Original comparison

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
