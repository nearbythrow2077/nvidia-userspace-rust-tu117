// Bind a primary context on a second thread without changing the parent's stack.
#include <cuda.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#define CHECK(call) do { CUresult rc = (call); if (rc) { \
    fprintf(stderr, "%s returned %d\n", #call, rc); exit(1); } } while (0)

static CUcontext primary;
static CUdeviceptr ptr;

static void *worker(void *unused) {
    (void)unused;
    CUcontext ctx;
    CHECK(cuCtxGetCurrent(&ctx));
    if (ctx) exit(1);
    CHECK(cuDevicePrimaryCtxRetain(&ctx, 0));
    if (ctx != primary) exit(1);
    CHECK(cuCtxSetCurrent(ctx));
    CHECK(cuMemsetD8(ptr, 0x5a, 16));
    CHECK(cuCtxSynchronize());
    CHECK(cuCtxPopCurrent(&ctx));
    if (ctx != primary) exit(1);
    CHECK(cuDevicePrimaryCtxRelease(0));
    return NULL;
}

int main(void) {
    pthread_t thread;
    CUcontext current;
    unsigned char bytes[16];
    CHECK(cuInit(0));
    CHECK(cuDevicePrimaryCtxRetain(&primary, 0));
    CHECK(cuCtxSetCurrent(primary));
    CHECK(cuMemAlloc(&ptr, sizeof bytes));
    CHECK(cuMemsetD8(ptr, 0, sizeof bytes));
    if (pthread_create(&thread, NULL, worker, NULL) || pthread_join(thread, NULL)) return 1;
    CHECK(cuCtxGetCurrent(&current));
    if (current != primary) return 1;
    CHECK(cuMemcpyDtoH(bytes, ptr, sizeof bytes));
    for (size_t i = 0; i < sizeof bytes; ++i) if (bytes[i] != 0x5a) return 1;
    CHECK(cuMemFree(ptr));
    CHECK(cuCtxSetCurrent(NULL));
    CHECK(cuDevicePrimaryCtxRelease(0));
    return fwrite(bytes, 1, sizeof bytes, stdout) == sizeof bytes ? 0 : 1;
}
