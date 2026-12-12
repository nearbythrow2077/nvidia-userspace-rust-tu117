// Two entry points in one SM75 image, with 12- and 80-byte arguments.
#include <cuda_runtime.h>
#include <cstdio>

struct Weights { int values[20]; };

__global__ void first(int *out, uint3 dims, unsigned count) {
    unsigned i = threadIdx.x;
    if (i < count) out[i] = dims.x + dims.y * i + dims.z;
}

__global__ void second(int *out, Weights weights) {
    unsigned i = threadIdx.x;
    if (i < 20) out[i] += weights.values[i];
}

#define CHECK(call) do { \
    cudaError_t error = (call); \
    if (error != cudaSuccess) { \
        std::fprintf(stderr, "%s: %s\n", #call, cudaGetErrorString(error)); \
        return 1; \
    } \
} while (0)

int main() {
    int *device, result[20];
    cudaStream_t stream;
    cudaEvent_t event;
    Weights weights;
    for (int i = 0; i < 20; ++i) weights.values[i] = 3 * i;
    CHECK(cudaSetDevice(0));
    CHECK(cudaStreamCreateWithFlags(&stream, cudaStreamNonBlocking));
    CHECK(cudaEventCreateWithFlags(&event, cudaEventDisableTiming));
    CHECK(cudaMalloc(&device, sizeof(result)));
    first<<<1, 32, 0, stream>>>(device, make_uint3(2, 4, 7), 20);
    CHECK(cudaGetLastError());
    second<<<1, 32, 0, stream>>>(device, weights);
    CHECK(cudaGetLastError());
    CHECK(cudaEventRecord(event, stream));
    CHECK(cudaEventSynchronize(event));
    CHECK(cudaMemcpyAsync(result, device, sizeof(result), cudaMemcpyDeviceToHost, stream));
    CHECK(cudaStreamSynchronize(stream));
    CHECK(cudaFree(device));
    CHECK(cudaEventDestroy(event));
    CHECK(cudaStreamDestroy(stream));
    for (int i = 0; i < 20; ++i) {
        if (result[i] != 9 + 7 * i) return 1;
        std::printf("%d\n", result[i]);
    }
}
