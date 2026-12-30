/* Compile this test with the same includes, renames and libraries as native/hwdec.c. */
#include "hwdec.c"

static int matches(const struct yapfast_picture* picture, const AVFrame* reference) {
    if (picture->width != reference->width || picture->height != reference->height ||
        reference->format != AV_PIX_FMT_NV12 || picture->v)
        return 0;
    for (int y = 0; y < reference->height; ++y)
        if (memcmp(picture->y + y * picture->y_stride, reference->data[0] + y * reference->linesize[0],
                   reference->width))
            return 0;
    for (int y = 0; y < reference->height / 2; ++y)
        if (memcmp(picture->u + y * picture->u_stride, reference->data[1] + y * reference->linesize[1],
                   reference->width))
            return 0;
    return 1;
}

static int check(int codec, const char* path) {
    char sizes[256];
    snprintf(sizes, sizeof sizes, "%s.sizes", path);
    FILE *input = fopen(path, "rb"), *lengths = fopen(sizes, "r");
    struct yapfast_hwdec* decoder = yapfast_hwdec_new(codec);
    AVFrame* reference = av_frame_alloc();
    if (!input || !lengths || !decoder || !reference)
        return 1;
    for (int i = 0; i < 240; ++i) {
        size_t n;
        if (fscanf(lengths, "%zu", &n) != 1 || n > 10000000)
            return 1;
        unsigned char* unit = malloc(n);
        struct yapfast_picture picture = {0};
        if (!unit || fread(unit, 1, n, input) != n)
            return 1;
        int result = yapfast_hwdec_decode(decoder, unit, n, &picture);
        free(unit);
        av_frame_unref(reference);
        if (result != 1 || av_hwframe_transfer_data(reference, decoder->hw_frame, 0) < 0 ||
            !matches(&picture, reference)) {
            fprintf(stderr, "%s failed at frame %d\n", path, i);
            return 1;
        }
    }
    printf("%s: 240 frames match FFmpeg NV12 transfer\n", path);
    av_frame_free(&reference);
    yapfast_hwdec_free(decoder);
    fclose(input);
    fclose(lengths);
    return 0;
}

int main(void) {
    return check(YAPFAST_HWDEC_H264, "target/watch.h264") ||
           check(YAPFAST_HWDEC_HEVC, "target/watch.hevc") ||
           check(YAPFAST_HWDEC_AV1, "target/watch.obu");
}
