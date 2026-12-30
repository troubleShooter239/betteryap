$source = Get-Content -Raw crates/yapfast-core/native/hwdec.c
$marker = '    int result = read_nv12(&decoder->readback, frame, picture);'
if (!$source.Contains($marker)) { throw 'Missing readback call' }
$branch = @'
    if (original) {
        av_frame_unref(decoder->reference);
        if (av_hwframe_transfer_data(decoder->reference, frame, 0) < 0)
            return -2;
        AVFrame* sw = decoder->reference;
        if (sw->format != AV_PIX_FMT_NV12)
            return -2;
        *picture = (struct yapfast_picture){sw->width, sw->height, sw->data[0], sw->data[1], NULL,
                                            sw->linesize[0], sw->linesize[1], 0};
        return 1;
    }
'@
$source.Replace('AVFrame* hw_frame;', 'AVFrame* hw_frame; AVFrame* reference;').Replace(
    'decoder->hw_frame = av_frame_alloc();','decoder->hw_frame = av_frame_alloc(); decoder->reference = av_frame_alloc();').Replace(
    'av_frame_free(&decoder->hw_frame);','av_frame_free(&decoder->hw_frame); av_frame_free(&decoder->reference);').Replace(
    $marker, $branch + "`n" + $marker) | Set-Content target/paired_hwdec.c -Encoding utf8
$archive=(Get-ChildItem target/measure/build/ffmpeg-src/*/out/yapfast_ffmpeg.lib | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
clang-cl /nologo /D_CRT_SECURE_NO_WARNINGS /O2 /MT /std:c17 /FIvendor/ffmpeg-src/gen/rename.h /Ivendor/ffmpeg-src/gen/windows-x86_64 /Ivendor/ffmpeg-src/ffmpeg /Ivendor/ffmpeg-src/ffmpeg/compat/stdbit /Itarget target/evidence/retest_readback.c /Fetarget/retest_readback.exe /link "$archive" dxguid.lib bcrypt.lib ole32.lib user32.lib /incremental:no
if ($LASTEXITCODE) {exit 1}
& ./target/retest_readback.exe > target/paired.csv
if ($LASTEXITCODE) {exit 1}
