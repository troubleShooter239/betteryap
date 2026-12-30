static int mode;
static double entered, submitted, now_us(void);
#include "timed.c"
#include <d3d12.h>
#define HR(x)                                                                                                          \
    do                                                                                                                 \
    {                                                                                                                  \
        HRESULT hr = (x);                                                                                              \
        if (FAILED(hr))                                                                                                \
        {                                                                                                              \
            printf("failure %s: %lx\n", #x, hr);                                                                       \
            return 1;                                                                                                  \
        }                                                                                                              \
    } while (0)
static int initialize()
{
    ID3D12Device *d;
    HR(D3D12CreateDevice(NULL, D3D_FEATURE_LEVEL_11_0, &IID_ID3D12Device, (void **)&d));
    D3D12_HEAP_PROPERTIES props = {.Type = D3D12_HEAP_TYPE_DEFAULT, .CreationNodeMask = 1, .VisibleNodeMask = 1};
    D3D12_RESOURCE_DESC desc = {.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                                .Width = 1920,
                                .Height = 1080,
                                .DepthOrArraySize = 1,
                                .MipLevels = 1,
                                .Format = DXGI_FORMAT_B8G8R8A8_UNORM,
                                .SampleDesc.Count = 1,
                                .Flags = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET |
                                         D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS};
    for (unsigned i = 1; i <= 3; i++)
    {
        WCHAR name[48];
        swprintf(name, 48, L"Local\\Yapfast-%016x", i);
        ID3D12Resource *tex;
        HR(ID3D12Device_CreateCommittedResource(d, &props, D3D12_HEAP_FLAG_SHARED, &desc, D3D12_RESOURCE_STATE_COMMON,
                                                NULL, &IID_ID3D12Resource, (void **)&tex));
        HANDLE handle;
        HR(ID3D12Device_CreateSharedHandle(d, (ID3D12DeviceChild *)tex, NULL, GENERIC_ALL, name, &handle));
    }
    return 0;
}
static int original;
static LARGE_INTEGER frequency;

static double now_us(void)
{
    LARGE_INTEGER value;
    QueryPerformanceCounter(&value);
    return (double)value.QuadPart * 1000000. / frequency.QuadPart;
}

static int run(int codec, const char *path)
{
    char sizes[256];
    snprintf(sizes, sizeof sizes, "%s.sizes", path);
    FILE *input = fopen(path, "rb"), *lengths = fopen(sizes, "r");
    struct yapfast_hwdec *dec = yapfast_hwdec_new(codec);
    HANDLE timer = CreateWaitableTimerExW(NULL, NULL, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
    if (!input || !lengths || !dec || !timer)
        return 1;
    unsigned char *units[240];
    size_t lens[240];
    for (int i = 0; i < 240; ++i)
    {
        if (fscanf(lengths, "%zu", &lens[i]) != 1 || lens[i] > 10000000)
            return 1;
        units[i] = malloc(lens[i]);
        if (!units[i] || fread(units[i], 1, lens[i], input) != lens[i])
            return 1;
    }
    fclose(input);
    fclose(lengths);
    double base = 0;
    unsigned char *packed = malloc(1920 * 1080 * 3 / 2);
    if (!packed)
        return 1;
    for (int i = -240; i < 5760; ++i)
    {
        int idx = (i + 240) % 240;
        int order = i < 0 ? 0 : (i / 240) % 6;
        mode = ((order < 3 ? idx : 239 - idx) + order) % 3;
        original = mode == 0;
        if (i == 0)
            base = now_us();
        double delay = base + i * 1000000.0 / 60.0 - now_us();
        if (delay > 1)
        {
            LARGE_INTEGER due;
            due.QuadPart = -(LONGLONG)(delay * 10.0);
            if (!SetWaitableTimer(timer, &due, 0, NULL, NULL, FALSE) ||
                WaitForSingleObject(timer, 1000) != WAIT_OBJECT_0)
                return 1;
        }
        struct yapfast_picture p = {0};
        double start = now_us();
        struct shared_target t = {.token = ((idx / 3) % 3) + 1,
                                  .slot = (idx / 3) % 3,
                                  .width = 1920,
                                  .height = 1080,
                                  .input_width = 1920,
                                  .input_height = 1080};
        int result = yapfast_hwdec_output(dec, units[idx], lens[idx], &p, original ? NULL : &t);
        if (!original && result != 2)
            return 1;
        double decoded = now_us();
        if (original)
        {
            if (result != 1 || p.width != 1920 || p.height != 1080 || p.v)
                return 1;
            for (int y = 0; y < 1080; ++y)
                memcpy(packed + y * 1920, p.y + y * p.y_stride, 1920);
            for (int y = 0; y < 540; ++y)
                memcpy(packed + (1080 + y) * 1920, p.u + y * p.u_stride, 1920);
        }
        double end = now_us();
        if (i >= 0)
            printf("%d,%d,%s,%.1f,%.1f,%.1f,%.1f,%u\n", codec, i,
                   original    ? "readback"
                   : mode == 1 ? "before"
                               : "after",
                   decoded - start, end - start, entered - start, submitted - entered,
                   original ? packed[(idx * 7993) % (1920 * 1080)] : 0);
    }
    CloseHandle(timer);
    free(packed);
    for (int i = 0; i < 240; ++i)
        free(units[i]);
    yapfast_hwdec_free(dec);
    return 0;
}

int main(void)
{
    if (initialize())
        return 1;
    QueryPerformanceFrequency(&frequency);
    printf("codec,frame,method,decode_us,with_read_us,pre_us,submit_us,sample\n");
    return run(0, "target/watch.h264") || run(1, "target/watch.hevc") || run(2, "target/watch.obu");
}
