#ifndef NVIDIA_USERSPACE_RE_H
#define NVIDIA_USERSPACE_RE_H
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Selected reconstructed APIs from NVIDIA 595.99.02. This is a partial API. */
const char *nvmlErrorString(int32_t code);
int32_t nvmlSystemGetNVMLVersion(char *buffer, uint32_t length);

/* Opaque handles belong to this library; never mix them with NVIDIA handles. */
typedef void *nvmlDevice_t;
typedef struct {
    char busIdLegacy[16];
    uint32_t domain, bus, device, pciDeviceId, pciSubSystemId;
    char busId[32];
} nvmlPciInfo_t;
int32_t nvmlInit(void);
int32_t nvmlInit_v2(void);
int32_t nvmlInitWithFlags(uint32_t flags);
int32_t nvmlShutdown(void);
int32_t nvmlDeviceGetCount(uint32_t *count);
int32_t nvmlDeviceGetCount_v2(uint32_t *count);
int32_t nvmlDeviceGetHandleByIndex(uint32_t index, nvmlDevice_t *output);
int32_t nvmlDeviceGetHandleByIndex_v2(uint32_t index, nvmlDevice_t *output);
int32_t nvmlDeviceGetHandleByUUID(const char *uuid, nvmlDevice_t *output);
int32_t nvmlDeviceGetHandleByPciBusId(const char *busId, nvmlDevice_t *output);
int32_t nvmlDeviceGetHandleByPciBusId_v2(const char *busId, nvmlDevice_t *output);
int32_t nvmlDeviceGetIndex(nvmlDevice_t device, uint32_t *index);
int32_t nvmlDeviceGetMinorNumber(nvmlDevice_t device, uint32_t *minor);
int32_t nvmlDeviceGetName(nvmlDevice_t device, char *output, uint32_t length);
int32_t nvmlDeviceGetUUID(nvmlDevice_t device, char *output, uint32_t length);
int32_t nvmlDeviceGetVbiosVersion(nvmlDevice_t device, char *output, uint32_t length);
int32_t nvmlDeviceGetArchitecture(nvmlDevice_t device, uint32_t *architecture);
int32_t nvmlDeviceGetCudaComputeCapability(nvmlDevice_t device, int32_t *major, int32_t *minor);
/* Old PCI variants write 32/36-byte prefixes; v3 uses the full 68-byte struct. */
int32_t nvmlDeviceGetPciInfo(nvmlDevice_t device, nvmlPciInfo_t *output);
int32_t nvmlDeviceGetPciInfo_v2(nvmlDevice_t device, nvmlPciInfo_t *output);
int32_t nvmlDeviceGetPciInfo_v3(nvmlDevice_t device, nvmlPciInfo_t *output);
int32_t nvmlSystemGetDriverVersion(char *output, uint32_t length);
/* Returns raw /proc cmdline bytes: interior NULs and later argv may be present. */
int32_t nvmlSystemGetProcessName(uint32_t pid, char *output, uint32_t length);

typedef struct { uint64_t total, free, used; } nvmlMemory_t;
typedef struct {
    uint32_t version;
    uint64_t total, reserved, free, used;
} nvmlMemory_v2_t;
typedef struct { uint64_t bar1Total, bar1Free, bar1Used; } nvmlBAR1Memory_t;
#define NVML_MEMORY_V2_VERSION UINT32_C(0x02000028)
/* Legacy used includes reserved; v2 reports reserved and used separately. */
int32_t nvmlDeviceGetMemoryInfo(nvmlDevice_t device, nvmlMemory_t *output);
int32_t nvmlDeviceGetMemoryInfo_v2(nvmlDevice_t device, nvmlMemory_v2_t *output);
int32_t nvmlDeviceGetBAR1MemoryInfo(nvmlDevice_t device, nvmlBAR1Memory_t *output);

/* sensor0 is the GPU; failed queries leave output unchanged. */
int32_t nvmlDeviceGetTemperature(nvmlDevice_t device, uint32_t sensor, uint32_t *output);
/* P0..P15 or UNKNOWN (32), not power consumption in watts. */
int32_t nvmlDeviceGetPerformanceState(nvmlDevice_t device, uint32_t *output);
int32_t nvmlDeviceGetPowerState(nvmlDevice_t device, uint32_t *output);
/* Clock types: graphics0, SM1, memory2, video3; output MHz. */
int32_t nvmlDeviceGetClockInfo(nvmlDevice_t device, uint32_t clock_type, uint32_t *output);
typedef struct { uint32_t gpu, memory; } nvmlUtilization_t;
int32_t nvmlDeviceGetUtilizationRates(nvmlDevice_t device, nvmlUtilization_t *output);

int32_t cuGetErrorName(int32_t code, const char **output);
int32_t cuGetErrorString(int32_t code, const char **output);
int32_t cuDriverGetVersion(int32_t *output);
int32_t NvEncodeAPIGetMaxSupportedVersion(uint32_t *output);
int32_t NvOFGetMaxSupportedApiVersion(uint32_t *output);

/* Independent scalar helpers only; ELF TLS data/dispatch ABI is not provided. */
const char *_nv023tls(const char *version);
void _nv021tls(void);
uint32_t _nv028tls(void);

/* Project-specific test entry point for a recovered internal NVENC helper. */
uint32_t nvrsNvencDecodeApiVersion(uint32_t packed, uint32_t *encoding_accepted);

#ifdef __cplusplus
}
#endif
#endif
