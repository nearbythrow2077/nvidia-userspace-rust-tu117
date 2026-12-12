// Tiny, standalone dynamic-runtime probes. No Driver API or project headers.
#include <cuda_runtime.h>
#include <cstdio>

#define CHECK(call) do { \
    cudaError_t status = (call); \
    if (status != cudaSuccess) { \
        std::fprintf(stderr, "%s: %s\n", #call, cudaGetErrorString(status)); \
        return 1; \
    } \
} while (0)

#ifdef MATRIX_MUL
constexpr int N = 9;
constexpr int count = N * N;
__global__ void matrixMul(const float *a, const float *b, float *c) {
    int row = blockIdx.y * blockDim.y + threadIdx.y;
    int col = blockIdx.x * blockDim.x + threadIdx.x;
    if (row >= N || col >= N) return;
    float sum = 0;
    for (int k = 0; k < N; ++k) sum += a[row * N + k] * b[k * N + col];
    c[row * N + col] = sum;
}
#else
constexpr int count = 65;
__global__ void vectorAdd(const float *a, const float *b, float *c) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < count) c[i] = a[i] + b[i];
}
#endif

int main() {
    float a[count], b[count], result[count];
    for (int i = 0; i < count; ++i) {
        a[i] = i % 7 - 3;
        b[i] = i % 11 - 5;
    }
    float *x, *y, *z;
    CHECK(cudaSetDevice(0));
    CHECK(cudaMalloc(&x, sizeof(a)));
    CHECK(cudaMalloc(&y, sizeof(b)));
    CHECK(cudaMalloc(&z, sizeof(result)));
    CHECK(cudaMemcpy(x, a, sizeof(a), cudaMemcpyHostToDevice));
    CHECK(cudaMemcpy(y, b, sizeof(b), cudaMemcpyHostToDevice));
    CHECK(cudaMemset(z, 0xff, sizeof(result)));
#ifdef MATRIX_MUL
    matrixMul<<<dim3(2, 2), dim3(8, 8)>>>(x, y, z);
#else
    vectorAdd<<<3, 32>>>(x, y, z);
#endif
    CHECK(cudaGetLastError());
    CHECK(cudaDeviceSynchronize());
    CHECK(cudaMemcpy(result, z, sizeof(result), cudaMemcpyDeviceToHost));
    CHECK(cudaFree(z));
    CHECK(cudaFree(y));
    CHECK(cudaFree(x));
    for (int i = 0; i < count; ++i) {
#ifdef MATRIX_MUL
        float expected = 0;
        for (int k = 0; k < N; ++k) expected += a[(i / N) * N + k] * b[k * N + i % N];
#else
        float expected = a[i] + b[i];
#endif
        if (result[i] != expected) {
            std::fprintf(stderr, "element %d: got %g, expected %g\n", i, result[i], expected);
            return 1;
        }
        std::printf("%g\n", result[i]);
    }
}
