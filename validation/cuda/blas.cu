// cuBLAS loads a compressed data-only SM75 module during initialization.
#include <cuda_runtime.h>
#include <cublas_v2.h>
#include <cstdio>

int main() {
    cublasHandle_t handle;
    if (cudaSetDevice(0) != cudaSuccess || cudaFree(nullptr) != cudaSuccess) return 1;
    if (cublasCreate(&handle) != CUBLAS_STATUS_SUCCESS) return 2;
    if (cudaGetLastError() != cudaSuccess) return 3;
    if (cublasDestroy(handle) != CUBLAS_STATUS_SUCCESS) return 4;
    std::puts("cuBLAS create and destroy passed");
}
