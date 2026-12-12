// Run only from verify_cuda_memory.py, in a time-limited child.
#include <cuda.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(call) do { \
    CUresult status = (call); \
    if (status != CUDA_SUCCESS) { \
        fprintf(stderr, "%s failed with status %d\n", #call, status); \
        return 1; \
    } \
} while (0)

int main(int argc, char **argv) {
    CUdevice gpu;
    CUcontext context;
    CHECK(cuInit(0));
    CHECK(cuDeviceGet(&gpu, 0));
    CHECK(cuCtxCreate(&context, CU_CTX_MAP_HOST, gpu));
    for (int i = 1; i < argc; ++i) {
        size_t n = strtoul(argv[i], NULL, 10);
        if (!n || n > (1 << 20)) return 1;
        void *host;
        CUdeviceptr device, mapped;
        CHECK(cuMemHostAlloc(&host, n, CU_MEMHOSTALLOC_DEVICEMAP));
        CHECK(cuMemHostGetDevicePointer(&mapped, host, 0));
        CHECK(cuMemAlloc(&device, n));
        if (mapped == device || fread(host, 1, n, stdin) != n) return 1;
        CHECK(cuMemcpyHtoD(device, host, n));
        memset(host, 0, n);
        CHECK(cuMemcpyDtoH(host, device, n));
        CHECK(cuMemFree(device));
        if (fwrite(host, 1, n, stdout) != n) return 1;
        CHECK(cuMemFreeHost(host));
    }
    CHECK(cuCtxDestroy(context));
    return 0;
}
