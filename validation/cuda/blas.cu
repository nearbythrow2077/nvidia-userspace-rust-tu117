// CUDA 12 cuBLAS uses a data-only SM75 module and an SM70 SGEMM image.
#include <cuda_runtime.h>
#include <cublas_v2.h>
#include <cstdio>

#define CHECK(call) do { \
    int status = (call); \
    if (status != 0) { \
        std::fprintf(stderr, "%s returned %d\n", #call, status); \
        return 1; \
    } \
} while (0)

int main() {
    cublasHandle_t handle;
    float *a, *b, *c;
    const float input[] = {1, 2, 3, 4};
    const float expected[] = {7, 10, 15, 22};
    const float alpha = 1, beta = 0;
    float output[4];
    CHECK(cudaSetDevice(0));
    CHECK(cudaFree(nullptr));
    CHECK(cublasCreate(&handle));
    CHECK(cudaMalloc(&a, sizeof(input)));
    CHECK(cudaMalloc(&b, sizeof(input)));
    CHECK(cudaMalloc(&c, sizeof(output)));
    CHECK(cudaMemcpy(a, input, sizeof(input), cudaMemcpyHostToDevice));
    CHECK(cudaMemcpy(b, input, sizeof(input), cudaMemcpyHostToDevice));
    CHECK(cublasSgemm(handle, CUBLAS_OP_N, CUBLAS_OP_N, 2, 2, 2,
                      &alpha, a, 2, b, 2, &beta, c, 2));
    CHECK(cudaMemcpy(output, c, sizeof(output), cudaMemcpyDeviceToHost));
    for (int i = 0; i < 4; ++i) {
        if (output[i] != expected[i]) return 1;
        std::printf("%.0f\n", output[i]);
    }
    CHECK(cudaFree(a));
    CHECK(cudaFree(b));
    CHECK(cudaFree(c));
    CHECK(cublasDestroy(handle));
}
