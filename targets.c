#define COBJMACROS
#include <d3d12.h>
#include <stdio.h>
#include <windows.h>
#define HR(x)                                                                                                          \
    do {                                                                                                               \
        HRESULT hr = (x);                                                                                              \
        if (FAILED(hr)) {                                                                                              \
            printf("failure %s: %lx\n", #x, hr);                                                                       \
            return 1;                                                                                                  \
        }                                                                                                              \
    } while (0)
static int initialize() {
    ID3D12Device* d;
    HR(D3D12CreateDevice(NULL, D3D_FEATURE_LEVEL_11_0, &IID_ID3D12Device, (void**)&d));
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
    for (unsigned i = 1; i <= 3; i++) {
        WCHAR name[48];
        swprintf(name, 48, L"Local\\Yapfast-%016x", i);
        ID3D12Resource* tex;
        HR(ID3D12Device_CreateCommittedResource(d, &props, D3D12_HEAP_FLAG_SHARED, &desc, D3D12_RESOURCE_STATE_COMMON,
                                                NULL, &IID_ID3D12Resource, (void**)&tex));
        HANDLE handle;
        HR(ID3D12Device_CreateSharedHandle(d, (ID3D12DeviceChild*)tex, NULL, GENERIC_ALL, name, &handle));
    }
    return 0;
}
int main(void) {
    if (initialize())
        return 1;
    puts("ready");
    fflush(stdout);
    getchar();
    return 0;
}
