//! Private CUDA 12 runtime interfaces, limited to the measured slots.
use super::*;
mod digest;
const CHECK: [u8; 16] = [
    0xd4, 8, 0x20, 0x55, 0xbd, 0xe6, 0x70, 0x4b, 0x8d, 0x34, 0xba, 0x12, 0x3c, 0x66, 0xe1, 0xf2,
];
static RT: OnceLock<[usize; 13]> = OnceLock::new();
static CHECKS: OnceLock<[usize; 3]> = OnceLock::new();
type Handle = *mut c_void;
const CONTEXT_IDS: [u8; 16] = [
    33, 49, 140, 96, 151, 20, 50, 72, 140, 166, 65, 255, 115, 36, 200, 242,
];
const TOOLS_TLS: [u8; 16] = [
    66, 216, 90, 129, 35, 246, 203, 71, 130, 152, 246, 231, 138, 58, 236, 220,
];
const CONTEXT_STORAGE: [u8; 16] = [
    198, 147, 51, 110, 17, 33, 223, 17, 168, 195, 104, 243, 85, 216, 149, 147,
];

const RUNTIME: [u8; 16] = [
    0x6b, 0xd5, 0xfb, 0x6c, 0x5b, 0xf4, 0xe7, 0x4a, 0x89, 0x87, 0xd9, 0x39, 0x12, 0xfd, 0x9d, 0xf9,
];
const CALLBACKS: [u8; 16] = [
    0xa0, 0x94, 0x79, 0x8c, 0x2e, 0x74, 0x2e, 0x74, 0x93, 0xf2, 8, 0, 0x20, 0x0c, 0x0a, 0x66,
];

unsafe extern "C" fn get_primary(out: *mut Handle, device: i32) -> i32 {
    // SAFETY: the runtime provides a CUcontext slot without retaining it.
    unsafe { primary(out, device, false) }
}

unsafe extern "C" fn callback_data<const N: usize>(out: *mut Handle, size: *mut usize) {
    static mut BUFFERS: ([[u64; 2]; 1024], [[u64; 2]; 14]) = ([[0; 2]; 1024], [[0; 2]; 14]);
    if !out.is_null() && !size.is_null() {
        // SAFETY: the uninstrumented runtime reads these static, initially
        // zero byte arrays and provides two writable result slots.
        unsafe {
            let bytes = if N == 1024 {
                (&raw mut BUFFERS.0).cast()
            } else {
                (&raw mut BUFFERS.1).cast()
            };
            out.write(bytes);
            size.write(N);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuGetExportTable(out: *mut *const usize, id: *const [u8; 16]) -> i32 {
    if out.is_null() || id.is_null() {
        return INVALID;
    }

    static HOOKS: OnceLock<[usize; 7]> = OnceLock::new();
    // SAFETY: the input CUuuid supplies exactly 16 bytes.
    let table = match unsafe { id.read() } {
        RUNTIME => RT
            .get_or_init(|| {
                let mut t = [0; 13];
                t[0] = 104;
                t[2] = get_primary as *const () as usize;
                t
            })
            .as_ptr(),
        CALLBACKS => HOOKS
            .get_or_init(|| {
                let mut t = [0; 7];
                t[0] = 56;
                t[2] = callback_data::<1024> as *const () as usize;
                t[6] = callback_data::<14> as *const () as usize;
                t
            })
            .as_ptr(),
        TOOLS_TLS => {
            static TLS: OnceLock<[usize; 3]> = OnceLock::new();
            TLS.get_or_init(|| [24, 0, cuCtxGetCurrent as *const () as usize])
                .as_ptr()
        }
        CONTEXT_IDS => {
            static IDS: OnceLock<[usize; 95]> = OnceLock::new();
            IDS.get_or_init(|| {
                let mut table = [0; 95];
                table[0] = 760;
                table[4] = cuCtxGetId as *const () as usize;
                table[39] = streams::stream_id as *const () as usize;
                table[51] = streams::resolve_stream as *const () as usize;
                table
            })
            .as_ptr()
        }
        CONTEXT_STORAGE => {
            static CLS: OnceLock<[usize; 4]> = OnceLock::new();
            CLS.get_or_init(|| {
                [
                    put as *const () as usize,
                    delete as *const () as usize,
                    get as *const () as usize,
                    0,
                ]
            })
            .as_ptr()
        }
        CHECK => CHECKS
            .get_or_init(|| [24, check as *const () as usize, 0])
            .as_ptr(),
        _ => std::ptr::null(),
    };
    // SAFETY: caller supplies a table pointer slot. Tables have static lifetime.
    unsafe { out.write(table) };
    if table.is_null() { INVALID } else { 0 }
}

type Destructor = unsafe extern "C" fn(Handle, Handle, Handle);
pub(super) struct Entry {
    context: Handle,
    key: Handle,
    data: Handle,
    destroy: Option<Destructor>,
}

impl Drop for Entry {
    fn drop(&mut self) {
        if let Some(f) = self.destroy.take() {
            // SAFETY: storage registration supplies the matching lifetime callback.
            unsafe { f(self.context, self.key, self.data) };
        }
    }
}

unsafe extern "C" fn put(
    context: Handle,
    key: Handle,
    data: Handle,
    destroy: Option<Destructor>,
) -> i32 {
    by_handle(context as usize, |id, s| {
        if key.is_null() || s.storage.contains_key(&(key as usize)) {
            return Err(INVALID);
        }
        s.storage.insert(
            key as usize,
            Entry {
                context: std::ptr::without_provenance_mut(id),
                key,
                data,
                destroy,
            },
        );
        Ok(())
    })
}

unsafe extern "C" fn delete(context: Handle, key: Handle) -> i32 {
    by_handle(context as usize, |_, s| {
        let mut entry = s.storage.remove(&(key as usize)).ok_or(500)?;
        entry.destroy = None;
        Ok(())
    })
}

unsafe extern "C" fn get(out: *mut Handle, context: Handle, key: Handle) -> i32 {
    by_handle(context as usize, |_, s| {
        if out.is_null() {
            return Err(INVALID);
        }
        let entry = s.storage.get(&(key as usize)).ok_or(500)?;
        // SAFETY: caller supplies a writable storage result slot.
        unsafe { out.write(entry.data) };
        Ok(())
    })
}

unsafe extern "C" {
    fn pthread_self() -> usize;
}

unsafe extern "C" fn check(version: u32, seconds: u64, out: *mut [u8; 16]) -> i32 {
    if out.is_null() {
        return INVALID;
    }
    let Some(dev) = DEVICE.get() else {
        return NOT_INITIALIZED;
    };
    let value = match version {
        12000 => 0x8ed383aa1f4cd1e83341181c03cb675cu128.to_le_bytes(),
        12001 => 0x8ed383aa1f4cd1e81841181c03cb675cu128.to_le_bytes(),
        12002 => {
            let (Some(runtime), Some(checks)) = (RT.get(), CHECKS.get()) else {
                return NOT_INITIALIZED;
            };
            // SAFETY: pthread_self has no preconditions on Linux.
            let thread = unsafe { pthread_self() } as u32;
            let mut input = Vec::with_capacity(76);
            for v in [
                crate::cuda::DRIVER_INTERFACE_VERSION as u32,
                version,
                std::process::id(),
                thread,
            ] {
                input.extend(v.to_le_bytes());
            }
            for v in [
                runtime.as_ptr() as u64,
                checks.as_ptr() as u64,
                checks[1] as u64,
                seconds,
            ] {
                input.extend(v.to_le_bytes());
            }
            input.extend(dev.uuid());
            let info = dev.info();
            for v in [info.pci_domain, info.pci_bus, info.pci_device] {
                input.extend(v.to_le_bytes());
            }
            digest::signature(&input)
        }
        _ => return UNSUPPORTED,
    };
    // SAFETY: the CUDA 12 runtime supplies a writable 16-byte result.
    unsafe { out.write(value) };
    0
}
