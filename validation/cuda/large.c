// Exercise allocations larger than the TU117's 256 MiB BAR1 aperture.
#include <cuda.h>
#include <stdio.h>
#include <string.h>

#define CHECK(call) do { \
    CUresult result = (call); \
    if (result != CUDA_SUCCESS) { \
        fprintf(stderr, "%s returned %d\n", #call, result); \
        return 1; \
    } \
} while (0)

static int check_edges(CUdeviceptr base, size_t bytes) {
    unsigned char input[257], output[257];
    for (size_t i = 0; i < sizeof(input); ++i) input[i] = (unsigned char)(3*i + 17);
    CHECK(cuMemcpyHtoD(base, input, sizeof(input)));
    CHECK(cuMemcpyDtoD(base + bytes - sizeof(input), base, sizeof(input)));
    CHECK(cuMemsetD8(base, 0x40, sizeof(input)));
    CHECK(cuMemcpyDtoH(output, base + bytes - sizeof(output), sizeof(output)));
    if (memcmp(input, output, sizeof(input))) return 1;
    return fwrite(output, 1, sizeof(output), stdout) != sizeof(output);
}

int main(void) {
    CUcontext ctx;
    CUdeviceptr base;
    const size_t bytes = 384u << 20;
    CHECK(cuInit(0));
    CHECK(cuCtxCreate(&ctx, 0, 0));
    CHECK(cuMemAlloc(&base, bytes));
    if (check_edges(base, bytes)) return 1;
    CHECK(cuMemFree(base));

    CUmemGenericAllocationHandle backing;
    CUmemAllocationProp prop = {0};
    prop.type = CU_MEM_ALLOCATION_TYPE_PINNED;
    prop.location.type = CU_MEM_LOCATION_TYPE_DEVICE;
    CUmemAccessDesc access = {prop.location, CU_MEM_ACCESS_FLAGS_PROT_READWRITE};
    CHECK(cuMemAddressReserve(&base, bytes, 0, 0, 0));
    CHECK(cuMemCreate(&backing, bytes, &prop, 0));
    CHECK(cuMemMap(base, bytes, 0, backing, 0));
    CHECK(cuMemRelease(backing));
    CHECK(cuMemSetAccess(base, bytes, &access, 1));
    if (check_edges(base, bytes)) return 1;
    CHECK(cuMemUnmap(base, bytes));
    CHECK(cuMemAddressFree(base, bytes));
    CHECK(cuCtxDestroy(ctx));
    return 0;
}
