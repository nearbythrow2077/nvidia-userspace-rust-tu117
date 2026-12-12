# ggml-cuda dynamic linkage on TU117

Evidence ID `ev_530347e54a39b2a4a12c80fd163b9ed36af8e6cecc37ca3bda2102e20f77792c`
identifies the local libggml-cuda.so by SHA-256. The llama.cpp checkout was
at `2ce91a907516f72be176f3bd9eb39a578b033060`. Its build cache selected
GGML_CUDA=ON and CMAKE_CUDA_ARCHITECTURES=75.

```sh
validation/verify_cuda_loader.sh
backend="$HOME/Projects/llama.cpp/build/bin/libggml-cuda.so"
nm -D --undefined-only "$backend" | grep ' U cu[A-Z]'
LD_LIBRARY_PATH="$PWD/target/cuda" timeout -k 2s 15s ldd -r "$backend"
LD_LIBRARY_PATH="$PWD/target/cuda-interop" timeout -k 2s 15s ldd -r "$backend"
```

The native target resolves cuGetErrorString. The other ten direct Driver
API imports were unresolved. The optional bridge resolved all ten by
exporting forwarding wrappers for the following groups.

* cuDeviceGet and cuDeviceGetAttribute
* cuMemAddressReserve and cuMemAddressFree
* cuMemGetAllocationGranularity, cuMemCreate and cuMemRelease
* cuMemMap, cuMemUnmap and cuMemSetAccess

The loader test used the installed 12.0 SDK to query cuDriverGetVersion
through cuGetProcAddress_v2. Both paths returned 13020. The bridge returned
a pointer in the vendor ELF as verified by dladdr and device/inode comparison.

These checks cover relocations and one CPU-only procedure lookup. Dynamic
requests by libcudart, cuBLAS and cuBLASLt remain outside this inventory.
The VMM calls have no live verification. No backend operation, model inference
or performance result follows from successful linkage.
