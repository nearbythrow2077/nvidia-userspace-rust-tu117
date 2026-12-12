// Exercise cross-thread communication through both shared allocation forms.
#include <cuda_runtime.h>
#include <cstdio>

// Nontrivial double constants force SM75 ptxas to emit .nv.constant2.
__global__ void __launch_bounds__(64) scale(int *out) {
    unsigned i = threadIdx.x;
    out[i] = (int)(out[i] * 1.23456789123 + i * 0.987654321123);
}

__global__ void exchange(int *out) {
    __shared__ volatile int block[384];
    extern __shared__ volatile int dynamic[];
    unsigned i = threadIdx.x;
    block[i] = 3 * i;
    dynamic[i] = 7 * i;
    __syncthreads();
    out[i] = block[31 - i] + dynamic[i ^ 1];
    if (i == 0) {
        unsigned dyn, total;
        asm volatile("mov.u32 %0, %%dynamic_smem_size;" : "=r"(dyn));
        asm volatile("mov.u32 %0, %%total_smem_size;" : "=r"(total));
        out[32] = dyn;
        out[33] = total;
    }
}

#define CHECK(call) do { \
    cudaError_t error = (call); \
    if (error != cudaSuccess) { \
        std::fprintf(stderr, "%s: %s\n", #call, cudaGetErrorString(error)); \
        return 1; \
    } \
} while (0)

int main() {
    int *device, result[34];
    cudaFuncAttributes attrs;
    CHECK(cudaSetDevice(0));
    CHECK(cudaFuncGetAttributes(&attrs, exchange));
    if (attrs.sharedSizeBytes != 1536 || attrs.maxDynamicSharedSizeBytes != 47616) return 1;
    CHECK(cudaMalloc(&device, sizeof(result)));
    CHECK(cudaFuncSetAttribute(exchange, cudaFuncAttributeMaxDynamicSharedMemorySize, 64000));
    CHECK(cudaFuncGetAttributes(&attrs, exchange));
    if (attrs.maxDynamicSharedSizeBytes != 64000) return 1;
    unsigned sizes[] = {128, 513, 47616};
    for (unsigned bytes : sizes) {
        exchange<<<1, 32, bytes>>>(device);
        CHECK(cudaGetLastError());
        CHECK(cudaMemcpy(result, device, sizeof(result), cudaMemcpyDeviceToHost));
        const unsigned total = (bytes + attrs.sharedSizeBytes + 255) & ~255u;
        if (result[32] != (int)bytes || result[33] != (int)total) return 1;
        std::printf("%d %d\n", result[32], result[33]);
        for (int i = 0; i < 32; ++i) {
            if (result[i] != 3 * (31 - i) + 7 * (i ^ 1)) return 1;
            std::printf("%d\n", result[i]);
        }
    }
    CHECK(cudaFuncGetAttributes(&attrs, scale));
    if (attrs.maxThreadsPerBlock != 64) return 1;
    scale<<<1, 32>>>(device);
    CHECK(cudaGetLastError());
    CHECK(cudaMemcpy(result, device, sizeof(result), cudaMemcpyDeviceToHost));
    for (int i = 0; i < 32; ++i) {
        int expected = 3 * (31 - i) + 7 * (i ^ 1);
        if (result[i] != (int)(expected * 1.23456789123 + i * 0.987654321123)) return 1;
        std::printf("%d\n", result[i]);
    }
    CHECK(cudaFree(device));
}
