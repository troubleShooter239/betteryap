foreach ($codec in 'h264','hevc','av1') {
    ffmpeg -v error -f lavfi -i testsrc2=size=1920x1080:rate=60 -frames:v 300 -pix_fmt yuv420p -c:v "${codec}_nvenc" -preset p4 -b:v 8M -g 120 -bf 2 -movflags +faststart -y "target/file-$codec.mp4"
    if ($LASTEXITCODE) {throw $codec}
}
