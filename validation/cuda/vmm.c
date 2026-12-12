// Reproduce ggml's growable pool and check remapping a retained allocation.
#include <cuda.h>
#include <stdio.h>

#define CHECK(call) do { \
    CUresult status = (call); \
    if (status != CUDA_SUCCESS) { \
        fprintf(stderr, "%s failed with status %d\n", #call, status); \
        return 1; \
    } \
} while (0)

int main(void) {
    CUmemAllocationProp prop = {0};
    prop.type = CU_MEM_ALLOCATION_TYPE_PINNED;
    prop.location.type = CU_MEM_LOCATION_TYPE_DEVICE;
    CUmemAccessDesc access = {prop.location, CU_MEM_ACCESS_FLAGS_PROT_READWRITE};
    size_t page, minimum;
    CUdeviceptr base;
    CUcontext ctx;
    CUmemGenericAllocationHandle first, second;
    CHECK(cuInit(0));
    CHECK(cuMemGetAllocationGranularity(&minimum, &prop, CU_MEM_ALLOC_GRANULARITY_MINIMUM));
    CHECK(cuMemGetAllocationGranularity(&page, &prop, CU_MEM_ALLOC_GRANULARITY_RECOMMENDED));
    if (minimum != page || page != (2u << 20)) return 1;
    CHECK(cuCtxCreate(&ctx, 0, 0));
    CHECK(cuMemAddressReserve(&base, 1ull << 35, 0, 0, 0));
    CHECK(cuMemCreate(&first, page, &prop, 0));
    CHECK(cuMemMap(base, page, 0, first, 0));
    CHECK(cuMemSetAccess(base, page, &access, 1));
    CHECK(cuMemsetD8(base + 3, 0x37, 257));
    CHECK(cuMemUnmap(base, page));
    CHECK(cuMemMap(base + page, page, 0, first, 0));
    CHECK(cuMemRelease(first));
    CHECK(cuMemSetAccess(base + page, page, &access, 1));
    CHECK(cuMemCreate(&second, page, &prop, 0));
    CHECK(cuMemMap(base, page, 0, second, 0));
    CHECK(cuMemRelease(second));
    CHECK(cuMemSetAccess(base, page, &access, 1));
    CHECK(cuMemsetD8(base + 3, 0x81, 257));
    for (int i = 0; i < 2; ++i) {
        unsigned char data[257];
        CHECK(cuMemcpyDtoH(data, base + i * page + 3, sizeof(data)));
        for (size_t j = 0; j < sizeof(data); ++j) if (data[j] != (i ? 0x37 : 0x81)) return 1;
        if (fwrite(data, 1, sizeof(data), stdout) != sizeof(data)) return 1;
    }
    CHECK(cuMemUnmap(base, 2 * page));
    CHECK(cuMemAddressFree(base, 1ull << 35));
    CHECK(cuCtxDestroy(ctx));
    return 0;
}
