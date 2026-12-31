# Attachment playback benchmark

## Publication timing retest

Use the toolchain and MP4 generation instructions below. Run the scripts one at a time on a clean checkout of the synchronization revision. They temporarily instrument the player or decoder and restore the files on exit. All results use Cargo measure. The helper process holds shared DX12 textures. The consumer reads the frame metadata and offers those textures without drawing to a monitor.

- Run ./target/attachment-evidence/sync.ps1 for the unpaced worker test. [sync.csv](sync.csv) has 12,960 rows. Mode 0 is software, 1 is shared with Flush1 ALL and 2 is shared with Flush1 VIDEO. Use stats.cjs and stages.cjs with the CSV path. QPC measures the device lock, blit and submission together, then the event wait including CPU wakeup. These are elapsed wall times. The stage script reports independent medians in the slowest 5% of frames. This isolates the queue change with no opportunity to prepare early.
- Run ./target/attachment-evidence/paced.ps1 for the [preparation-only trial](preparation.csv), then ./target/attachment-evidence/deadlines.ps1 for the [complete change](deadlines.csv). Both write target/paced.csv and print a summary. Run node target/attachment-evidence/paced.cjs target/attachment-evidence/deadlines.csv to verify the published summary. The two experiments use different sessions. Compare A with B within each session.
- The real play() loop opens local files without sound and runs its decoder and presentation threads. Each codec plays eight times in ABBA BAAB order. A selects the previous ALL event, no advance preparation and the original 1 to 20 ms channel timeout. B uses VIDEO and advance preparation. Only the complete change adds fractional deadline accounting and Windows frame sleeps. The test records time on the playback clock immediately after publication minus the file presentation timestamp. It excludes startup through the first second and reports nearest-rank p50, p95 and p99 over published frames. Each condition has 960 scheduled timestamps per codec. Missing publications are counted separately. A late poll can miss an already published slot and is counted as unseen. A negative value would indicate early publication.
- To isolate wakeup jitter, compile tick.rs with rustc -O and run it on Windows. It compares 60 waits of 5 ms on an idle channel with 60 sleeps. Timer behavior depends on host load and timer settings.

## Original attachment playback benchmark

Tested on Windows 11 x64 with Ryzen 7 7800X3D and GeForce RTX 4080 SUPER. Place this directory at target/attachment-evidence in the PR checkout. Use PowerShell 7, Developer PowerShell x64, LLVM, NASM, Rust, Node.js and FFmpeg with NVENC. Set LIBCLANG_PATH as in docs/building.md.

1. Run ./target/attachment-evidence/inputs.ps1 to generate three 300-picture 1080p60 MP4 clips from testsrc2, 8-bit 4:2:0, NVENC p4 at 8 Mbit/s, GOP 120 and two requested B frames.
2. From a clean checkout run ./target/attachment-evidence/measure.ps1. This temporarily includes measure.rs in video.rs, runs Cargo with the measure profile and restores the original file. The targets helper holds three shared DX12 textures in another process until its stdin closes.
3. To check the recorded data, run node target/attachment-evidence/stats.cjs target/attachment-evidence/file-results.csv. Output columns are codec, mode, sample count, p50, p95 and p99 in milliseconds. The script checks frame counts and matching presentation times.

Mode 0 uses the existing software decoder, RGBA conversion and copy to the mapped slot. Mode 1 uses hardware decode, readback and conversion into the slot. Mode 2 uses hardware decode and shared DX12 output. All modes run in one binary. This compares code paths, not separate builds. The six permutations of run order each start fresh decoders. Each run discards 60 warmup frames and records 240. Quantiles use nearest rank across 1,440 samples per codec and path. Each timed shared frame must have an empty pixel payload.

The unpaced loop times demux and decode from memory through publication at 1920x1080 with the producer and consumer serialized. It excludes startup, audio, network, pacing, actual window drawing and queue overlap. These are worker times, not display latency or CPU utilization. Hardware decode can overlap with presentation in normal playback.

For the renderer test set YAPFAST_ATTACHMENT_TEST_DIR to the absolute target directory containing the clips and WGPU_BACKEND to dx12 on Windows or gl on Linux. Run cargo test --locked --profile fast -p yapfast-iced --lib shared_attachment_textures -- --ignored --nocapture (inside the Nix dev shell on Linux). Linux GPU execution has not been verified on this Windows host.
