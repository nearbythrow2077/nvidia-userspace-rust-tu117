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
        printf("%s missing symbol %d attributes", i == 1 ? "cubin" : "ptx", missing);
        for (int key = 0; key <= 15; ++key) {
            int value = -42;
            CHECK(cuFuncGetAttribute(&value, (CUfunction_attribute)key, fn));
            printf(" %d", value);
        }
        putchar('\n');
        CUfunction_attribute key = CU_FUNC_ATTRIBUTE_MAX_DYNAMIC_SHARED_SIZE_BYTES;
        int blocks[] = {1, 32, 65, 128, 256, 384, 512, 1024, 1025};
        int shared[] = {0, 4097, 16384, 21845, 49152, 49153};
        for (unsigned k = 0; k < sizeof(blocks)/sizeof(blocks[0]); k++) {
            for (unsigned j = 0; j < sizeof(shared)/sizeof(shared[0]); j++) {
                int count, with_flags;
                CHECK(cuOccupancyMaxActiveBlocksPerMultiprocessor(&count, fn, blocks[k], shared[j]));
                CHECK(cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags(
                    &with_flags, fn, blocks[k], shared[j], CU_OCCUPANCY_DISABLE_CACHING_OVERRIDE));
                if (count != with_flags) return 1;
                printf("occupancy %d %d %d\n", blocks[k], shared[j], count);
            }
        }
        int sizes[] = {-1, 0, 128, 49152, 65536, 65537};
        for (unsigned j = 0; j < sizeof(sizes)/sizeof(sizes[0]); ++j) {
            int current = -1;
            CUresult status = cuFuncSetAttribute(fn, key, sizes[j]);
            CHECK(cuFuncGetAttribute(&current, key, again));
            printf("dynamic %d result %d now %d\n", sizes[j], status, current);
        }
        CHECK(cuModuleUnload(module));
    }
    CHECK(cuCtxDestroy(ctx));
    return 0;
}
