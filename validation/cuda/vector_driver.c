// Run via verify_cuda_vector.py. Load the same SM75 cubin in each process.
#include <cuda.h>
#include <stdio.h>
#include <stdlib.h>

#ifndef RUNS
#define RUNS 1
#endif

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
    CHECK(cuInit(0));
    CHECK(cuDeviceGet(&gpu, 0));
    CHECK(cuCtxCreate(&ctx, 0, gpu));
    CHECK(cuModuleLoad(&module, argv[1]));
    CHECK(cuModuleGetFunction(&kernel, module, "vector_add"));
    CHECK(cuMemAlloc(&x, sizeof(a)));
    CHECK(cuMemAlloc(&y, sizeof(b)));
    CHECK(cuMemAlloc(&z, sizeof(result)));
    void *params[] = {&x, &y, &z, &n};
    for (unsigned run = 0; run < RUNS; ++run) {
        n = 65 - (run % 65);
        for (unsigned i = 0; i < 65; ++i) {
            a[i] = (float)i - 5 + run;
            b[i] = (float)i * 0.5f + 1;
        }
        CHECK(cuMemcpyHtoD(x, a, sizeof(a)));
        CHECK(cuMemcpyHtoD(y, b, sizeof(b)));
        CHECK(cuMemsetD8(z, 0xff, sizeof(result)));
        unsigned width = 32u << (run % 3);
        CHECK(cuLaunchKernel(kernel, (n+width-1)/width, 1, 1, width, 1, 1, 0, NULL, params, NULL));
        CHECK(cuCtxSynchronize());
        CHECK(cuMemcpyDtoH(result, z, sizeof(result)));
        for (unsigned i = 0; i < n; ++i) {
            if (result[i] != a[i] + b[i]) {
                fprintf(stderr, "run %u element %u differed\n", run, i);
                return 1;
            }
        }
        for (size_t i = n * sizeof(float); i < sizeof(result); ++i) {
            if (((unsigned char *)result)[i] != 0xff) return 1;
        }
        if (fwrite(result, sizeof(float), 65, stdout) != 65) return 1;
    }
    CHECK(cuMemFree(z));
    CHECK(cuMemFree(y));
    CHECK(cuMemFree(x));
    CHECK(cuModuleUnload(module));
    CHECK(cuCtxDestroy(ctx));
    return 0;
}
