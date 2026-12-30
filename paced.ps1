$ErrorActionPreference='Stop'
"run,rev,codec,engine,cpu_pct_one_core,p95_us,over_16_67_ms,seconds" | Set-Content target/paced.csv -Encoding ascii
foreach ($run in 1..3) {
 foreach ($ext in 'h264','hevc','obu') {
  $order = if ($run % 2) {'before','after'} else {'after','before'}
  foreach ($rev in $order) {
   $result = & ".\target\$rev.exe" "target/watch.$ext" paced
   if ($LASTEXITCODE -or !$result -or (($rev -eq 'after') -ne ($result -match 'D3D11VA'))) {throw "$rev $ext $result"}
   "$run,$rev,$result" | Add-Content target/paced.csv -Encoding ascii
  }
 }
}
