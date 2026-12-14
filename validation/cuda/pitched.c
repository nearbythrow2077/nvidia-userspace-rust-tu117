// Exercise a full command batch plus a partial batch, including untouched padding.
#include <cuda.h>
#include <stdio.h>
#include <string.h>
#define CHECK(call) do { CUresult rc = (call); if (rc) { \
    fprintf(stderr, "%s returned %d\n", #call, rc); return 1; } } while (0)

int main(void) {
    CUcontext ctx;
    CUstream stream;
    CUdeviceptr src, dst;
    enum { ROWS = 67, SP = 128, DP = 256, WIDTH = 97 };
    unsigned char input[SP * (ROWS + 1)], output[DP * (ROWS + 2)], expected[sizeof output];
    for (size_t i = 0; i < sizeof input; ++i) input[i] = (unsigned char)(i * 7 + i / SP);
    memset(expected, 0xcc, sizeof expected);
    for (int y = 0; y < ROWS; ++y)
        memcpy(expected + DP * (y + 2) + 15, input + SP * (y + 1) + 3, WIDTH);
    CHECK(cuInit(0));
    CHECK(cuCtxCreate(&ctx, 0, 0));
    CHECK(cuStreamCreate(&stream, CU_STREAM_NON_BLOCKING));
    CHECK(cuMemAlloc(&src, sizeof input));
    CHECK(cuMemAlloc(&dst, sizeof output));
    CHECK(cuMemcpyHtoD(src, input, sizeof input));
    CHECK(cuMemsetD8Async(dst, 0xcc, sizeof output, stream));
    CUDA_MEMCPY2D copy = {
        .srcMemoryType = CU_MEMORYTYPE_DEVICE, .srcDevice = src,
        .srcPitch = SP, .srcXInBytes = 3, .srcY = 1,
        .dstMemoryType = CU_MEMORYTYPE_DEVICE, .dstDevice = dst,
        .dstPitch = DP, .dstXInBytes = 15, .dstY = 2,
        .WidthInBytes = WIDTH, .Height = ROWS
    };
    CHECK(cuMemcpy2DAsync(&copy, stream));
    CHECK(cuStreamSynchronize(stream));
    CHECK(cuMemcpyDtoH(output, dst, sizeof output));
    CHECK(cuMemFree(dst));
    CHECK(cuMemFree(src));
    CHECK(cuStreamDestroy(stream));
    CHECK(cuCtxDestroy(ctx));
    if (memcmp(output, expected, sizeof expected)) return 1;
    return fwrite(output, 1, sizeof output, stdout) == sizeof output ? 0 : 1;
}
