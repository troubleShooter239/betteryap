# Run from a clean checkout with these evidence files in target/attachment-evidence.
$ErrorActionPreference='Stop'
clang-cl /nologo /std:c17 /O2 target/attachment-evidence/targets.c /Fetarget/targets.exe /link d3d12.lib dxguid.lib
if ($LASTEXITCODE) {throw 'DX12 target build failed'}
$path = 'crates/yapfast-core/src/video_player.rs'
$source = [IO.File]::ReadAllText($path)
$test = '#[cfg(all(windows,test))]' + "`n" + 'include!("../../../target/attachment-evidence/paced.rs");'
$instrumented = $source.Replace('prepare_next(shared, writer, &mut presenter);','if !OLD.load(Ordering::Relaxed) { prepare_next(shared, writer, &mut presenter); }').Replace('state.clock.until(picture.time)', 'if OLD.load(Ordering::Relaxed) { Duration::from_millis(picture.time.saturating_sub(state.clock.now()).clamp(1,20)) } else { state.clock.until(picture.time) }').Replace('if cfg!(windows) && timed {','if !OLD.load(Ordering::Relaxed) && cfg!(windows) && timed {').Replace('match picture.image {','let prepared=matches!(picture.image,Image::Ready(_)); match picture.image {').Replace('state.shown = Some(picture.time);','sample(state.clock,picture.time,prepared); state.shown = Some(picture.time);') + "`n" + $test + "`n"
$file='crates/yapfast-core/native/file_output.h'
$native=[IO.File]::ReadAllText($file)
$markers='static int previous;
static LARGE_INTEGER begin, submitted, done, frequency;
void set_trial(int before) { previous=before; QueryPerformanceFrequency(&frequency); }
double submission_us(void) { return 1e6*(submitted.QuadPart-begin.QuadPart)/frequency.QuadPart; }
double waiting_us(void) { return 1e6*(done.QuadPart-submitted.QuadPart)/frequency.QuadPart; }
'
$profile=$native.Replace('struct presenter {',$markers + 'struct presenter {').Replace('device->lock(device->lock_ctx);','QueryPerformanceCounter(&begin); device->lock(device->lock_ctx);').Replace('D3D11_CONTEXT_TYPE_VIDEO,','previous ? D3D11_CONTEXT_TYPE_ALL : D3D11_CONTEXT_TYPE_VIDEO,').Replace('device->unlock(device->lock_ctx);','device->unlock(device->lock_ctx); QueryPerformanceCounter(&submitted);').Replace('    return sent;','    QueryPerformanceCounter(&done); return sent;')
try {
    [IO.File]::WriteAllText($file,$profile)
    [IO.File]::WriteAllText($path,$instrumented)
    cargo test --locked --profile measure -p yapfast-core --lib paced_attachments -- --ignored --nocapture
    if ($LASTEXITCODE) {throw 'benchmark failed'}
    node target/attachment-evidence/paced.cjs target/paced.csv
    if ($LASTEXITCODE) {throw 'validation failed'}
} finally {
    if ([IO.File]::ReadAllText($file) -ceq $profile) {[IO.File]::WriteAllText($file,$native)}
    if ([IO.File]::ReadAllText($path) -ceq $instrumented) {
        [IO.File]::WriteAllText($path,$source)
    } else {throw 'video_player.rs changed during the run. Remove the temporary include manually.'}
}
