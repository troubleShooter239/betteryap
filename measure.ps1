$ErrorActionPreference='Stop'
"run,rev,codec,engine,cpu_ms_per_frame,fps" | Set-Content target/results.csv -Encoding ascii
foreach ($run in 1..5) {
 foreach ($ext in 'h264','hevc','obu') {
  $order = if ($run % 2) {'before','after'} else {'after','before'}
  foreach ($rev in $order) {
   $result = & ".\target\$rev.exe" "target/watch.$ext"
   if ($LASTEXITCODE -or !$result -or (($rev -eq 'after') -ne ($result -match 'D3D11VA'))) {throw "$rev $ext $result"}
   "$run,$rev,$result" | Add-Content target/results.csv -Encoding ascii
  }
 }
}
