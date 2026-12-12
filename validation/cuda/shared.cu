// Exercise cross-thread communication through both shared allocation forms.
#include <cuda_runtime.h>
#include <cstdio>

__global__ void exchange(int *out) {
    __shared__ volatile int block[384];
    extern __shared__ volatile int dynamic[];
    unsigned i = threadIdx.x;
    block[i] = 3 * i;
    dynamic[i] = 7 * i;
    __syncthreads();
    out[i] = block[31 - i] + dynamic[i ^ 1];
}

#define CHECK(call) do { \
    cudaError_t error = (call); \
    if (error != cudaSuccess) { \
        std::fprintf(stderr, "%s: %s\n", #call, cudaGetErrorString(error)); \
        return 1; \
    } \
} while (0)

int main() {
    int *device, result[32];
    cudaFuncAttributes attrs;
    CHECK(cudaSetDevice(0));
    CHECK(cudaFuncGetAttributes(&attrs, exchange));
    if (attrs.sharedSizeBytes != 1536 || attrs.maxDynamicSharedSizeBytes != 47616) return 1;
    CHECK(cudaMalloc(&device, sizeof(result)));
    unsigned sizes[] = {128, 513, 47616};
    for (unsigned bytes : sizes) {
        exchange<<<1, 32, bytes>>>(device);
        CHECK(cudaGetLastError());
        CHECK(cudaMemcpy(result, device, sizeof(result), cudaMemcpyDeviceToHost));
        for (int i = 0; i < 32; ++i) {
            if (result[i] != 3 * (31 - i) + 7 * (i ^ 1)) return 1;
            std::printf("%d\n", result[i]);
        }
    }
    CHECK(cudaFree(device));
}
