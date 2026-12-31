# Run from a clean checkout with these evidence files in target/attachment-evidence.
$ErrorActionPreference='Stop'
clang-cl /nologo /std:c17 /O2 target/attachment-evidence/targets.c /Fetarget/targets.exe /link d3d12.lib dxguid.lib
if ($LASTEXITCODE) {throw 'DX12 target build failed'}
$path = 'crates/yapfast-core/src/video.rs'
$source = [IO.File]::ReadAllText($path)
$test = '#[cfg(all(windows,test))]' + "`n" + 'include!("../../../target/attachment-evidence/measure.rs");'
$instrumented = $source + "`n" + $test + "`n"
try {
    [IO.File]::WriteAllText($path,$instrumented)
    cargo test --locked --profile measure -p yapfast-core --lib attachment_latency -- --ignored --nocapture
    if ($LASTEXITCODE) {throw 'benchmark failed'}
    node target/attachment-evidence/stats.cjs target/file-results.csv
    if ($LASTEXITCODE) {throw 'validation failed'}
} finally {
    if ([IO.File]::ReadAllText($path) -ceq $instrumented) {
        [IO.File]::WriteAllText($path,$source)
    } else {throw 'video.rs changed during the run. Remove the temporary include manually.'}
}
