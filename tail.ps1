$ErrorActionPreference = 'Stop'
node target/evidence/instrument.cjs
if ($LASTEXITCODE) {throw 'instrumentation failed'}
$archive=(Get-ChildItem target/measure/build/ffmpeg-src/*/out/yapfast_ffmpeg.lib | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
clang-cl /nologo /D_CRT_SECURE_NO_WARNINGS /O2 /MT /std:c17 /FIvendor/ffmpeg-src/gen/rename.h /Ivendor/ffmpeg-src/gen/windows-x86_64 /Ivendor/ffmpeg-src/ffmpeg /Ivendor/ffmpeg-src/ffmpeg/compat/stdbit /Itarget /Icrates/yapfast-core/native target/evidence/tail.c /Fetarget/tail.exe /link "$archive" d3d12.lib dxguid.lib bcrypt.lib ole32.lib user32.lib /incremental:no
if ($LASTEXITCODE) {throw 'build failed'}
& ./target/tail.exe > target/tail.csv
if ($LASTEXITCODE) {throw 'benchmark failed'}
node target/evidence/tail_stats.cjs target/tail.csv
