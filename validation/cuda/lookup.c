// Resolve metadata only. Never call cuInit or create a CUDA context.
#define _GNU_SOURCE
#include <cuda.h>
#include <dlfcn.h>
#include <stdio.h>
#include <sys/stat.h>

int main(int argc, char **argv) {
    void *entry = NULL;
    CUdriverProcAddressQueryResult query;
    CUresult status = cuGetProcAddress("cuDriverGetVersion", &entry, CUDA_VERSION,
                                      CU_GET_PROC_ADDRESS_DEFAULT, &query);
    if (argc != 2 || status != CUDA_SUCCESS ||
        query != CU_GET_PROC_ADDRESS_SUCCESS || !entry) return 1;
    Dl_info origin;
    struct stat loaded, expected;
    if (!dladdr(entry, &origin) || stat(origin.dli_fname, &loaded) ||
        stat(argv[1], &expected) || loaded.st_dev != expected.st_dev ||
        loaded.st_ino != expected.st_ino) return 1;
    CUresult (*get_version)(int *) = (CUresult (*)(int *))entry;
    int version;
    if (get_version(&version) != CUDA_SUCCESS) return 1;
    printf("vendor lookup version %d\n", version);
    return 0;
}
