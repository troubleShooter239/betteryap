# Attachment playback benchmark

Tested on Windows 11 x64 with Ryzen 7 7800X3D and GeForce RTX 4080 SUPER. Place this directory at target/attachment-evidence in the PR checkout. Use PowerShell 7, Developer PowerShell x64, LLVM, NASM, Rust, Node.js and FFmpeg with NVENC. Set LIBCLANG_PATH as in docs/building.md.

1. Run ./target/attachment-evidence/inputs.ps1 to generate three 300-picture 1080p60 MP4 clips from testsrc2, 8-bit 4:2:0, NVENC p4 at 8 Mbit/s, GOP 120 and two requested B frames.
2. From a clean checkout run ./target/attachment-evidence/measure.ps1. This temporarily includes measure.rs in video.rs, runs Cargo with the measure profile and restores the original file. The targets helper holds three shared DX12 textures in another process until its stdin closes.
3. To check the recorded data, run node target/attachment-evidence/stats.cjs target/attachment-evidence/file-results.csv. Output columns are codec, mode, sample count, p50, p95 and p99 in milliseconds. The script checks frame counts and matching presentation times.

Mode 0 uses the existing software decoder, RGBA conversion and copy to the mapped slot. Mode 1 uses hardware decode, readback and conversion into the slot. Mode 2 uses hardware decode and shared DX12 output. All modes run in one binary. This compares code paths, not separate builds. The six permutations of run order each start fresh decoders. Each run discards 60 warmup frames and records 240. Quantiles use nearest rank across 1,440 samples per codec and path. Each timed shared frame must have an empty pixel payload.

The unpaced loop times demux and decode from memory through publication at 1920x1080 with the producer and consumer serialized. It excludes startup, audio, network, pacing, actual window drawing and queue overlap. These are worker times, not display latency or CPU utilization. Hardware decode can overlap with presentation in normal playback.

For the renderer test set YAPFAST_ATTACHMENT_TEST_DIR to the absolute target directory containing the clips and WGPU_BACKEND to dx12 on Windows or gl on Linux. Run cargo test --locked --profile fast -p yapfast-iced --lib shared_attachment_textures -- --ignored --nocapture (inside the Nix dev shell on Linux). Linux GPU execution has not been verified on this Windows host.
