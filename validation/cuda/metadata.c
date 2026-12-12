// CPU-only application linked against the installed CUDA SDK.
#include <cuda.h>
#include <stdio.h>

int main(void) {
    int version = -1;
    const char *name = NULL, *description = NULL;
    if (cuDriverGetVersion(&version) != CUDA_SUCCESS ||
        cuGetErrorName(CUDA_ERROR_INVALID_VALUE, &name) != CUDA_SUCCESS ||
        cuGetErrorString(CUDA_ERROR_INVALID_VALUE, &description) != CUDA_SUCCESS ||
        !name || !description) {
        return 1;
    }
    printf("%d %s %s\n", version, name, description);
    return 0;
}
