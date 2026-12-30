const fs = require('fs');
const read = p => fs.readFileSync(p, 'utf8').replaceAll('\r', '');
const write = fs.writeFileSync;
const dir="crates/yapfast-core/native/";
const old=read("target/evidence/before_video.h").slice(read("target/evidence/before_video.h").indexOf("struct video_output")).replace(/\b(video_output|video_processor|close_processor|configure_processor|open_output|present_video)\b/g,"baseline_$1");
write("target/timed.c",read(dir+"hwdec.c").replace('#include "shared_video.h"','#include "shared_video.h"\n'+old).replace('    struct video_processor video;', '    struct video_processor video;\n    struct baseline_video_processor before;').replace('    close_processor(&decoder->video);','    baseline_close_processor(&decoder->before);\n    close_processor(&decoder->video);').replace('    if (present_video(&decoder->video, device, frame, target)) {',`    entered = now_us();
    if (mode == 1 ? baseline_present_video(&decoder->before, device, frame, target)
                  : present_video(&decoder->video, device, frame, target)) {`).replaceAll('if (WaitForSingleObject(r->ready','submitted = now_us();\n    if (WaitForSingleObject(r->ready'));
