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
    // Reproduce the transposed 4 x 64 x 384 product from DSV4_HC_POST.
    constexpr int m = 4, n = 64, k = 384;
    float left[m*k], right[n*k], product[m*n];
    for (int i = 0; i < m*k; ++i) left[i] = i % 17 - 8;
    for (int i = 0; i < n*k; ++i) right[i] = i % 13 - 6;
    CHECK(cudaMalloc(&a, sizeof(left)));
    CHECK(cudaMalloc(&b, sizeof(right)));
    CHECK(cudaMalloc(&c, sizeof(product)));
    CHECK(cudaMemcpy(a, left, sizeof(left), cudaMemcpyHostToDevice));
    CHECK(cudaMemcpy(b, right, sizeof(right), cudaMemcpyHostToDevice));
    CHECK(cublasSgemm(handle, CUBLAS_OP_T, CUBLAS_OP_N, m, n, k,
                      &alpha, a, k, b, k, &beta, c, m));
    CHECK(cudaMemcpy(product, c, sizeof(product), cudaMemcpyDeviceToHost));
    for (int col = 0; col < n; ++col) {
        for (int row = 0; row < m; ++row) {
            float sum = 0;
            for (int j = 0; j < k; ++j) sum += left[row*k+j] * right[col*k+j];
            if (product[col*m+row] != sum) return 1;
            std::printf("%.0f\n", product[col*m+row]);
        }
    }
    CHECK(cudaFree(a));
    CHECK(cudaFree(b));
    CHECK(cudaFree(c));
    CHECK(cublasDestroy(handle));
}
