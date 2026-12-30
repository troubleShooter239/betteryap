$ErrorActionPreference = 'Stop'
$orders = 'before after opt','opt after before','after opt before','before opt after','opt before after','after before opt'
foreach ($mode in 'paced','unpaced') {
    $out = "target/retest-$mode.csv"
    $fields = if ($mode -eq 'paced') { 'cpu_pct_one_core,p95_us,over_16_67_ms,seconds' } else { 'cpu_ms_per_frame,fps' }
    "run,rev,codec,engine,$fields" | Set-Content $out -Encoding ascii
    $repeats = if ($mode -eq 'paced') { 6 } else { 5 }
    foreach ($run in 1..$repeats) {
        foreach ($ext in 'h264','hevc','obu') {
            foreach ($rev in ($orders[$run-1] -split ' ')) {
                $result = & ".\target\$rev.exe" "target/watch.$ext" $mode
                if ($LASTEXITCODE -or !$result -or (($rev -ne 'before') -ne ($result -match 'D3D11VA'))) {
                    throw "$rev $ext $result"
                }
                "$run,$rev,$result" | Add-Content $out -Encoding ascii
            }
        }
    }
}
