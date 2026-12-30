/* retest_readback.ps1 inserts one branch in a temporary copy of hwdec.c.
 * Both methods see the same stream on the same GPU decoder. */
static int original;
#include "paired_hwdec.c"

static LARGE_INTEGER frequency;

static double now_us(void) {
    LARGE_INTEGER value;
    QueryPerformanceCounter(&value);
    return (double)value.QuadPart * 1000000. / frequency.QuadPart;
}

static int run(int codec, const char* path) {
    char sizes[256];
    snprintf(sizes, sizeof sizes, "%s.sizes", path);
    FILE *input = fopen(path, "rb"), *lengths = fopen(sizes, "r");
    struct yapfast_hwdec* dec = yapfast_hwdec_new(codec);
    HANDLE timer = CreateWaitableTimerExW(NULL, NULL, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
    if (!input || !lengths || !dec || !timer)
        return 1;
    unsigned char* units[240];
    size_t lens[240];
    for (int i = 0; i < 240; ++i) {
        if (fscanf(lengths, "%zu", &lens[i]) != 1 || lens[i] > 10000000)
            return 1;
        units[i] = malloc(lens[i]);
        if (!units[i] || fread(units[i], 1, lens[i], input) != lens[i])
            return 1;
    }
    fclose(input);
    fclose(lengths);
    double base = 0;
    unsigned char* packed = malloc(1920 * 1080 * 3 / 2);
    if (!packed)
        return 1;
    for (int i = -240; i < 1920; ++i) {
        int idx = (i + 240) % 240;
        original = ((idx % 4 == 0 || idx % 4 == 3) != ((i / 240) & 1));
        if (i == 0)
            base = now_us();
        double delay = base + i * 1000000.0 / 60.0 - now_us();
        if (delay > 1) {
            LARGE_INTEGER due;
            due.QuadPart = -(LONGLONG)(delay * 10.0);
            if (!SetWaitableTimer(timer, &due, 0, NULL, NULL, FALSE) ||
                WaitForSingleObject(timer, 1000) != WAIT_OBJECT_0)
                return 1;
        }
        struct yapfast_picture p = {0};
        double start = now_us();
        int result = yapfast_hwdec_decode(dec, units[idx], lens[idx], &p);
        double decoded = now_us();
        if (result != 1 || p.width != 1920 || p.height != 1080 || p.v)
            return 1;
        for (int y = 0; y < 1080; ++y)
            memcpy(packed + y * 1920, p.y + y * p.y_stride, 1920);
        for (int y = 0; y < 540; ++y)
            memcpy(packed + (1080 + y) * 1920, p.u + y * p.u_stride, 1920);
        double end = now_us();
        if (i >= 0)
            printf("%d,%d,%s,%.1f,%.1f,%u\n",codec,i,original ? "original":"mapped",
                   decoded-start,end-start,packed[(idx * 7993) % (1920 * 1080)]);
    }
    CloseHandle(timer);
    free(packed);
    for (int i = 0; i < 240; ++i)
        free(units[i]);
    yapfast_hwdec_free(dec);
    return 0;
}

int main(void) {
    QueryPerformanceFrequency(&frequency);
    printf("codec,frame,method,decode_us,with_read_us,sample\n");
    return run(0, "target/watch.h264") || run(1, "target/watch.hevc") || run(2, "target/watch.obu");
}
