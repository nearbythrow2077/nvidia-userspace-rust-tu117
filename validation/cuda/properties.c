// Include padding in the comparison by starting with a zeroed buffer.
#include <cuda_runtime_api.h>
#include <stdio.h>

int main(void) {
    struct cudaDeviceProp properties = {0};
    if (cudaGetDeviceProperties(&properties, 0) != cudaSuccess) return 1;
    return fwrite(&properties, sizeof(properties), 1, stdout) == 1 ? 0 : 1;
}
