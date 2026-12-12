// Two functions reference the same initialized global via UMOV relocations.
#include <cuda_runtime.h>
#include <cstdio>

static __device__ volatile int table[4] = {11, 7, 13, 23};

__global__ void update(int increment) {
    unsigned i = threadIdx.x;
    table[i] += increment;
}

__global__ void lookup(int *out) {
    unsigned i = threadIdx.x;
    out[i] = table[i % 4];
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
    const int initial[4] = {11, 7, 13, 23};
    CHECK(cudaSetDevice(0));
    void *address = nullptr;
    size_t bytes = 0;
    CHECK(cudaGetSymbolSize(&bytes, table));
    CHECK(cudaGetSymbolAddress(&address, table));
    if (!address || bytes != sizeof(initial)) return 1;
    CHECK(cudaMalloc(&device, sizeof(result)));
    for (int step = 0; step < 3; ++step) {
        if (step) {
            update<<<1, 4>>>(5);
            CHECK(cudaGetLastError());
        }
        lookup<<<1, 32>>>(device);
        CHECK(cudaGetLastError());
        CHECK(cudaMemcpy(result, device, sizeof(result), cudaMemcpyDeviceToHost));
        int current[4];
        CHECK(cudaMemcpy(current, address, bytes, cudaMemcpyDeviceToHost));
        for (int i = 0; i < 4; ++i) {
            if (current[i] != initial[i] + 5 * step) return 1;
        }
        for (int i = 0; i < 32; ++i) {
            if (result[i] != initial[i % 4] + 5 * step) return 1;
            std::printf("%d\n", result[i]);
        }
    }
    CHECK(cudaFree(device));
}
