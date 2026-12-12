// Run via verify_cuda_vector.py. Load the same SM75 cubin in each process.
#include <cuda.h>
#include <stdio.h>
#include <stdlib.h>

#define CHECK(call) do { \
    CUresult status = (call); \
    if (status != CUDA_SUCCESS) { \
        fprintf(stderr, "%s failed with status %d\n", #call, status); \
        return 1; \
    } \
} while (0)

int main(int argc, char **argv) {
    if (argc != 2) return 1;
    CUdevice gpu;
    CUcontext ctx;
    CUmodule module;
    CUfunction kernel;
    CUdeviceptr x, y, z;
    unsigned n = 65;
    float a[65], b[65], result[65];
    for (unsigned i = 0; i < n; ++i) {
        a[i] = (float)i - 5;
        b[i] = (float)i * 0.5f + 1;
    }
    CHECK(cuInit(0));
    CHECK(cuDeviceGet(&gpu, 0));
    CHECK(cuCtxCreate(&ctx, 0, gpu));
    CHECK(cuModuleLoad(&module, argv[1]));
    CHECK(cuModuleGetFunction(&kernel, module, "vector_add"));
    CHECK(cuMemAlloc(&x, sizeof(a)));
    CHECK(cuMemAlloc(&y, sizeof(b)));
    CHECK(cuMemAlloc(&z, sizeof(result)));
    CHECK(cuMemcpyHtoD(x, a, sizeof(a)));
    CHECK(cuMemcpyHtoD(y, b, sizeof(b)));
    CHECK(cuMemsetD8(z, 0xff, sizeof(result)));
    void *params[] = {&x, &y, &z, &n};
    CHECK(cuLaunchKernel(kernel, 3, 1, 1, 32, 1, 1, 0, NULL, params, NULL));
    CHECK(cuCtxSynchronize());
    CHECK(cuMemcpyDtoH(result, z, sizeof(result)));
    CHECK(cuMemFree(z));
    CHECK(cuMemFree(y));
    CHECK(cuMemFree(x));
    CHECK(cuModuleUnload(module));
    CHECK(cuCtxDestroy(ctx));
    for (unsigned i = 0; i < n; ++i) {
        if (result[i] != a[i] + b[i]) {
            fprintf(stderr, "element %u differed\n", i);
            return 1;
        }
    }
    return fwrite(result, sizeof(float), n, stdout) == n ? 0 : 1;
}
