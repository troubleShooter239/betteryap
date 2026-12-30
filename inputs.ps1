foreach ($codec in 'h264','hevc','av1') {
  $ext = if ($codec -eq 'av1') {'obu'} else {$codec}
  $path = "target/watch.$ext"
  ffmpeg -v error -f lavfi -i testsrc2=size=1920x1080:rate=60 -frames:v 240 -pix_fmt yuv420p -c:v "${codec}_nvenc" -preset p4 -b:v 8M -g 120 -bf 0 -f $ext -y $path
  ffprobe -v error -show_entries packet=size -of csv=p=0 $path | Set-Content "$path.sizes" -Encoding ascii
  "$codec $((Get-Content "$path.sizes").Count) $((Get-Item $path).Length) $((Get-Content "$path.sizes" | Measure-Object -Sum).Sum)"
}
