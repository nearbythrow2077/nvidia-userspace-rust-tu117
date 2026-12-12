// Two streams exchange a changing payload using a re-recorded event.
#include <cuda.h>
#include <stdio.h>
#include <string.h>

#define CHECK(call) do { \
    CUresult result = (call); \
    if (result != CUDA_SUCCESS) { \
        fprintf(stderr, "%s failed with status %d\n", #call, result); \
        return 1; \
    } \
} while (0)

int main(void) {
    CUcontext ctx;
    CUstream a, b;
    CUevent ready;
    CUdeviceptr src, dst;
    unsigned char *input, *output;
    unsigned flags;
    size_t available, heap, total;
    const int n = 4097;
    CHECK(cuInit(0));
    CHECK(cuCtxCreate(&ctx, 0, 0));
    CHECK(cuMemGetInfo(&available, &heap));
    CHECK(cuDeviceTotalMem(&total, 0));
    if (!available || available > heap || heap != total) return 1;
    CHECK(cuStreamCreate(&a, CU_STREAM_NON_BLOCKING));
    CHECK(cuStreamCreate(&b, CU_STREAM_DEFAULT));
    CUstream streams[] = {NULL, CU_STREAM_LEGACY, CU_STREAM_PER_THREAD, a, b};
    unsigned long long ids[5];
    for (int i = 0; i < 5; ++i) {
        unsigned long long repeated;
        CHECK(cuStreamGetId(streams[i], &ids[i]));
        CHECK(cuStreamGetId(streams[i], &repeated));
        if (!ids[i] || repeated != ids[i]) return 1;
        for (int j = 0; j < i; ++j) {
            if ((ids[i] == ids[j]) != (i == 1 && j == 0)) return 1;
        }
    }
    CHECK(cuStreamGetFlags(a, &flags));
    if (flags != CU_STREAM_NON_BLOCKING) return 1;
    CHECK(cuEventCreate(&ready, CU_EVENT_DISABLE_TIMING));
    CHECK(cuEventQuery(ready));
    CHECK(cuMemHostAlloc((void **)&input, n, 0));
    CHECK(cuMemHostAlloc((void **)&output, n, 0));
    CHECK(cuMemAlloc(&src, n));
    CHECK(cuMemAlloc(&dst, n));
    for (int i = 0; i < 8; ++i) {
        for (int j = 0; j < n; ++j) input[j] = (unsigned char)(i + j);
        CHECK(cuMemcpyHtoDAsync(src, input, n, a));
        CHECK(cuMemsetD8Async(src + 3, i, 64, a));
        CHECK(cuEventRecord(ready, a));
        CHECK(cuStreamWaitEvent(b, ready, 0));
        CHECK(cuMemcpyDtoDAsync(dst, src, n, b));
        // Alternate the direction of a disjoint, unaligned in-pool copy.
        int from = i % 2 ? 3072 : 13;
        int to = i % 2 ? 13 : 3072;
        CHECK(cuMemcpyDtoDAsync(dst + to, dst + from, 1025, b));
        CHECK(cuMemcpyDtoHAsync(output, dst, n, b));
        CHECK(cuStreamSynchronize(b));
        CHECK(cuEventSynchronize(ready));
        CHECK(cuEventQuery(ready));
        CHECK(cuStreamQuery(a));
        memset(input + 3, i, 64);
        memcpy(input + to, input + from, 1025);
        if (memcmp(input, output, n) || fwrite(output, 1, n, stdout) != (size_t)n) return 1;
    }
    CHECK(cuMemFree(dst));
    CHECK(cuMemFree(src));
    CHECK(cuMemFreeHost(output));
    CHECK(cuMemFreeHost(input));
    CHECK(cuEventDestroy(ready));
    CHECK(cuStreamDestroy(a));
    CHECK(cuStreamDestroy(b));
    CHECK(cuCtxDestroy(ctx));
    return 0;
}
