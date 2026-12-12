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
    int count;
    CHECK(cuDeviceGetCount(&count));
    if (count != 1) return 1;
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
#ifdef TEST_COPY
        CUdeviceptr second;
        unsigned char *probe = malloc(n + 2);
        if (!probe) return 1;
        CHECK(cuMemAlloc(&second, n + 2));
        CHECK(cuMemsetD8(second, 0, n + 2));
        CHECK(cuMemsetD8(second + 1, 0xa5, n));
        CHECK(cuMemcpyDtoH(probe, second, n + 2));
        if (probe[0] || probe[n + 1]) return 1;
        for (size_t j = 1; j <= n; ++j) if (probe[j] != 0xa5) return 1;
        free(probe);
        CHECK(cuMemcpyHtoD(device, host, n));
        CHECK(cuMemcpyDtoD(second + 1, device, n));
        memset(host, 0, n);
        CHECK(cuMemcpyDtoH(host, second + 1, n));
        CHECK(cuMemFree(second));
#else
        CHECK(cuMemcpyHtoD(device, host, n));
        memset(host, 0, n);
        CHECK(cuMemcpyDtoH(host, device, n));
#endif
        CHECK(cuMemFree(device));
        if (fwrite(host, 1, n, stdout) != n) return 1;
        CHECK(cuMemFreeHost(host));
    }
    CHECK(cuCtxSynchronize());
    CHECK(cuCtxDestroy(context));
    return 0;
}
