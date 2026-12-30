$archive=(Get-ChildItem target/measure/build/ffmpeg-src/*/out/yapfast_ffmpeg.lib | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
clang-cl /nologo /D_CRT_SECURE_NO_WARNINGS /O2 /MT /std:c17 /FIvendor/ffmpeg-src/gen/rename.h /Ivendor/ffmpeg-src/gen/windows-x86_64 /Ivendor/ffmpeg-src/ffmpeg /Ivendor/ffmpeg-src/ffmpeg/compat/stdbit /Icrates/yapfast-core/native target/evidence/check_pixels.c /Fetarget/check_pixels.exe /link "$archive" dxguid.lib bcrypt.lib ole32.lib user32.lib /incremental:no
if ($LASTEXITCODE) {exit 1}
& ./target/check_pixels.exe
if ($LASTEXITCODE) {exit 1}
