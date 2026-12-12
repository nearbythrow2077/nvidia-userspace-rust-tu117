// File-based module lifecycle and metadata only. No kernel submission.
#include <cuda.h>
#include <stdio.h>

#define CHECK(call) do { \
    CUresult status = (call); \
    if (status != CUDA_SUCCESS) { \
        fprintf(stderr, "%s failed with status %d\n", #call, status); \
        return 1; \
    } \
} while (0)

int main(int argc, char **argv) {
    if (argc != 4) return 1;
    CUdevice gpu;
    CUcontext ctx;
    CUmodule module;
    CHECK(cuInit(0));
    CHECK(cuDeviceGet(&gpu, 0));
    CHECK(cuCtxCreate(&ctx, 0, gpu));
    CUresult missing = cuModuleLoad(&module, argv[3]);
    if (missing != CUDA_ERROR_FILE_NOT_FOUND) return 1;
    printf("missing file %d\n", missing);
    for (int i = 1; i <= 2; ++i) {
        CUfunction fn, again;
        CHECK(cuModuleLoad(&module, argv[i]));
        missing = cuModuleGetFunction(&fn, module, "not_a_kernel");
        if (missing != CUDA_ERROR_NOT_FOUND) return 1;
        CHECK(cuModuleGetFunction(&fn, module, "vector_add"));
        CHECK(cuModuleGetFunction(&again, module, "vector_add"));
        if (!fn || fn != again) return 1;
        int regs, sm;
        CHECK(cuFuncGetAttribute(&regs, CU_FUNC_ATTRIBUTE_NUM_REGS, fn));
        CHECK(cuFuncGetAttribute(&sm, CU_FUNC_ATTRIBUTE_BINARY_VERSION, fn));
        printf("%s missing symbol %d registers %d SM %d\n",
               i == 1 ? "cubin" : "ptx", missing, regs, sm);
        CHECK(cuModuleUnload(module));
    }
    CHECK(cuCtxDestroy(ctx));
    return 0;
}
