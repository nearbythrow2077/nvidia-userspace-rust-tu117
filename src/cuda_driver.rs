//! Synchronous TU117 Driver API subset. Only current bindings are thread-local.
//! All exported raw pointers follow the CUDA C caller's lifetime contract.
mod contexts;
use contexts::*;
mod device;
mod lookup;
mod module;
mod pitched;
mod streams;
mod tables;
mod vmm;
use crate::cuda_context::{
    Allocation, Context, ContextDevice, ContextError, CopyQueue, MemoryKind,
};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

const INVALID: i32 = 1;
const NOT_INITIALIZED: i32 = 3;
const BAD_DEVICE: i32 = 101;
const BAD_CONTEXT: i32 = 201;
const UNSUPPORTED: i32 = 801;
type Result<T> = std::result::Result<T, i32>;
type Buffer = Allocation<'static>;

static DEVICE: OnceLock<ContextDevice> = OnceLock::new();
static NEXT: AtomicUsize = AtomicUsize::new(0x1000);

struct Session {
    context_id: u64,
    context: Rc<Context>,
    queue: RefCell<CopyQueue<'static>>,
    device: BTreeMap<u64, RefCell<Buffer>>,
    host: BTreeMap<usize, u64>,
    modules: BTreeMap<usize, module::Module>,
    libraries: BTreeMap<usize, usize>,
    scratch: Option<Buffer>,
    staging: RefCell<Option<Buffer>>,
    streams: streams::Streams,
    vmm: vmm::Arena,
    storage: BTreeMap<usize, tables::Entry>,
}

fn status(result: Result<()>) -> i32 {
    result.err().unwrap_or(0)
}

fn error(e: ContextError) -> i32 {
    match e {
        ContextError::InvalidDevice | ContextError::UnsupportedDevice => 100,
        ContextError::InvalidContext => BAD_CONTEXT,
        ContextError::OutOfBounds | ContextError::InvalidSize | ContextError::Encode(_) => INVALID,
        ContextError::OutOfAddressSpace => 2,
        ContextError::Timeout => 702,
        _ => 999,
    }
}

impl Session {
    fn locate(&self, ptr: u64) -> Result<(&RefCell<Buffer>, usize)> {
        for buffer in self.modules.values().filter_map(|m| m.globals.as_ref()) {
            let global = buffer.borrow();
            if let Some(offset) = ptr.checked_sub(global.gpu_address())
                && offset < global.len_bytes() as u64
            {
                return Ok((buffer, offset as usize));
            }
        }
        let (&base, buffer) = self.device.range(..=ptr).next_back().ok_or(INVALID)?;
        Ok((buffer, (ptr - base) as usize))
    }

    // For pageable host pointers, hold a mapped staging allocation through
    // fence completion. Owned pinned pointers take the direct path.
    unsafe fn transfer(
        &self,
        device: u64,
        host: *mut c_void,
        size: usize,
        upload: bool,
    ) -> Result<()> {
        let len = u32::try_from(size).map_err(|_| INVALID)?;
        let (buffer, offset) = self.locate(device)?;
        if host.is_null() || size == 0 {
            return Err(INVALID);
        }
        let mut queue = self.queue.borrow_mut();
        if let Some(addr) = self.host.get(&(host as usize)) {
            let pinned = self.device.get(addr).ok_or(INVALID)?;
            if std::ptr::eq(pinned, buffer) {
                return Err(UNSUPPORTED);
            }
            return if upload {
                queue.copy(&mut buffer.borrow_mut(), offset, &pinned.borrow(), 0, len)
            } else {
                queue.copy(&mut pinned.borrow_mut(), 0, &buffer.borrow(), offset, len)
            }
            .map_err(error);
        }
        // One private, cached system-memory mapping per synchronous session.
        // Keep large model uploads transient so they cannot pin GiBs at rest.
        const CACHE_LIMIT: usize = 1 << 20;
        let cached = size <= CACHE_LIMIT;
        let mut staging = match cached.then(|| self.staging.take()).flatten() {
            Some(buf) if buf.len_bytes() >= size => buf,
            _ => self
                .context
                .allocate_shared(
                    MemoryKind::PinnedHost,
                    if cached {
                        size.next_power_of_two().max(65536)
                    } else {
                        size
                    },
                )
                .map_err(error)?,
        };
        let ptr = staging.cpu_address().cast::<u8>();
        if upload {
            // SAFETY: staging owns at least size cached, CPU-mapped bytes.
            // The caller supplies a readable range distinct from this private
            // mapping. No DMA is in flight when a cached buffer is reused.
            unsafe { std::ptr::copy_nonoverlapping(host.cast::<u8>(), ptr, size) };
            queue
                .copy(&mut buffer.borrow_mut(), offset, &staging, 0, len)
                .map_err(error)?;
        } else {
            queue
                .copy(&mut staging, 0, &buffer.borrow(), offset, len)
                .map_err(error)?;
            // SAFETY: the copy fence has completed. The caller provides a
            // disjoint writable range and the staging allocation remains live.
            unsafe { std::ptr::copy_nonoverlapping(ptr, host.cast::<u8>(), size) };
        }
        // Early errors, in particular timeout, never put a buffer back.
        if cached {
            self.staging.replace(Some(staging));
        }
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn cuInit(flags: u32) -> i32 {
    if flags != 0 {
        return INVALID;
    }
    if DEVICE.get().is_none() {
        match ContextDevice::open(0) {
            Ok(device) => {
                let _ = DEVICE.set(device);
            }
            Err(e) => return error(e),
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGetCount(count: *mut i32) -> i32 {
    if DEVICE.get().is_none() {
        return NOT_INITIALIZED;
    }
    if count.is_null() {
        return INVALID;
    }
    // SAFETY: the caller supplies writable output. This backend exposes
    // only the single TU117 successfully opened and registered by cuInit.
    unsafe { count.write(1) };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDeviceGet(out: *mut i32, ordinal: i32) -> i32 {
    if DEVICE.get().is_none() {
        return NOT_INITIALIZED;
    }
    if out.is_null() {
        return INVALID;
    }
    if ordinal != 0 {
        return BAD_DEVICE;
    }
    // SAFETY: caller owns the checked output slot.
    unsafe { out.write(ordinal) };
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn cuCtxSynchronize() -> i32 {
    current(|s| s.queue.borrow_mut().synchronize().map_err(error))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemAlloc_v2(out: *mut u64, bytes: usize) -> i32 {
    current(|s| {
        if out.is_null() || bytes == 0 {
            return Err(INVALID);
        }
        let buf = s.context.device_buffer(bytes).map_err(error)?;
        let ptr = buf.gpu_address();
        s.device.insert(ptr, RefCell::new(buf));
        // SAFETY: the checked output receives an owned GPU address.
        unsafe { out.write(ptr) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemFree_v2(ptr: u64) -> i32 {
    current(|s| {
        if ptr == 0 {
            return Ok(());
        }
        if s.vmm.contains(ptr) || s.host.values().any(|&base| base == ptr) {
            return Err(INVALID);
        }
        s.device
            .remove(&ptr)
            .ok_or(INVALID)?
            .into_inner()
            .free()
            .map_err(error)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemHostAlloc(out: *mut *mut c_void, bytes: usize, flags: u32) -> i32 {
    current(|s| {
        if out.is_null() || bytes == 0 {
            return Err(INVALID);
        }
        if flags & !2 != 0 {
            return Err(UNSUPPORTED);
        }
        let buf = s
            .context
            .allocate_shared(MemoryKind::PinnedHost, bytes)
            .map_err(error)?;
        let ptr = buf.cpu_address();
        s.host.insert(ptr as usize, buf.gpu_address());
        s.device.insert(buf.gpu_address(), RefCell::new(buf));
        // SAFETY: caller owns the output. The registry retains the mapping.
        unsafe { out.write(ptr) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemHostGetDevicePointer_v2(
    out: *mut u64,
    ptr: *mut c_void,
    flags: u32,
) -> i32 {
    current(|s| {
        if out.is_null() || flags != 0 {
            return Err(INVALID);
        }
        let &address = s.host.get(&(ptr as usize)).ok_or(INVALID)?;
        // SAFETY: caller owns the checked output.
        unsafe { out.write(address) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemFreeHost(ptr: *mut c_void) -> i32 {
    current(|s| {
        let address = s.host.remove(&(ptr as usize)).ok_or(INVALID)?;
        s.device
            .remove(&address)
            .ok_or(INVALID)?
            .into_inner()
            .free()
            .map_err(error)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemcpyHtoD_v2(dst: u64, src: *const c_void, bytes: usize) -> i32 {
    // SAFETY: the caller guarantees readable host memory for this transfer.
    current(|s| unsafe { s.transfer(dst, src.cast_mut(), bytes, true) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemcpyDtoH_v2(dst: *mut c_void, src: u64, bytes: usize) -> i32 {
    // SAFETY: the caller guarantees writable host memory for this transfer.
    current(|s| unsafe { s.transfer(src, dst, bytes, false) })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemcpyDtoD_v2(dst: u64, src: u64, size: usize) -> i32 {
    current(|s| {
        let (dst, to) = s.locate(dst)?;
        let (src, from) = s.locate(src)?;
        let n = u32::try_from(size).map_err(|_| INVALID)?;
        if std::ptr::eq(src, dst) {
            return s
                .queue
                .borrow_mut()
                .copy_within(&mut dst.borrow_mut(), to, from, n)
                .map_err(error);
        }
        s.queue
            .borrow_mut()
            .copy(&mut dst.borrow_mut(), to, &src.borrow(), from, n)
            .map_err(error)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemsetD8_v2(dst: u64, value: u8, size: usize) -> i32 {
    current(|s| {
        let (buffer, offset) = s.locate(dst)?;
        let n = u32::try_from(size).map_err(|_| INVALID)?;
        s.queue
            .borrow_mut()
            .fill(&mut buffer.borrow_mut(), offset, value, n)
            .map_err(error)
    })
}
