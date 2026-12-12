//! Serialized streams. All transfers and grids wait for GPU completion
//! before returning, including the asynchronous ABI entry points.
use super::*;
type Handle = *mut c_void;
const INVALID_HANDLE: i32 = 400;

#[derive(Default)]
pub(super) struct Streams {
    flags: BTreeMap<usize, u32>,
    legacy: std::cell::OnceCell<usize>,
    per_thread: RefCell<std::collections::HashMap<std::thread::ThreadId, usize>>,
    // Zero denotes an unrecorded (already complete) event. Otherwise the
    // value is the serial number of a completed channel fence.
    events: BTreeMap<usize, u64>,
    completed: u64,
}

impl Streams {
    pub(super) fn validate(&self, stream: Handle) -> Result<()> {
        // Null, legacy default and per-thread special handles.
        if stream as usize <= 2 || self.flags.contains_key(&(stream as usize)) {
            Ok(())
        } else {
            Err(INVALID_HANDLE)
        }
    }

    fn resolve(&self, stream: Handle) -> Result<usize> {
        self.validate(stream)?;
        if stream as usize > 2 {
            return Ok(stream as usize);
        }
        // Null and CU_STREAM_LEGACY share an ID. The per-thread stream
        // has its own identity even though the same channel executes both.
        let new_id = || NEXT.fetch_add(1, Ordering::Relaxed);
        if stream as usize == 2 {
            Ok(*self
                .per_thread
                .borrow_mut()
                .entry(std::thread::current().id())
                .or_insert_with(new_id))
        } else {
            Ok(*self.legacy.get_or_init(new_id))
        }
    }

    fn complete(&self, event: Handle) -> Result<()> {
        let value = self.events.get(&(event as usize)).ok_or(INVALID_HANDLE)?;
        if *value <= self.completed {
            Ok(())
        } else {
            Err(600)
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemGetInfo_v2(free: *mut usize, total: *mut usize) -> i32 {
    current(|_| {
        if free.is_null() || total.is_null() {
            return Err(INVALID);
        }
        let (available, heap) = DEVICE
            .get()
            .ok_or(NOT_INITIALIZED)?
            .heap_info()
            .map_err(error)?;
        // SAFETY: the ABI requires two writable size_t slots.
        unsafe {
            free.write(available as usize);
            total.write(heap as usize);
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuStreamCreate(out: *mut Handle, flags: u32) -> i32 {
    current(|s| {
        if out.is_null() || flags > 1 {
            return Err(INVALID);
        }
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        s.streams.flags.insert(id, flags);
        // SAFETY: caller supplies a writable stream handle slot.
        unsafe { out.write(std::ptr::without_provenance_mut(id)) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuStreamGetFlags(stream: Handle, out: *mut u32) -> i32 {
    current(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        let flags = s
            .streams
            .flags
            .get(&(stream as usize))
            .ok_or(INVALID_HANDLE)?;
        // SAFETY: caller supplies a writable flags slot.
        unsafe { out.write(*flags) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuStreamDestroy_v2(stream: Handle) -> i32 {
    current(|s| {
        s.streams
            .flags
            .remove(&(stream as usize))
            .map(|_| ())
            .ok_or(INVALID_HANDLE)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuStreamQuery(stream: Handle) -> i32 {
    current(|s| s.streams.validate(stream))
}

#[unsafe(no_mangle)]
pub extern "C" fn cuStreamSynchronize(stream: Handle) -> i32 {
    current(|s| {
        s.streams.validate(stream)?;
        s.queue.borrow_mut().synchronize().map_err(error)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuEventCreate(out: *mut Handle, flags: u32) -> i32 {
    current(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        if flags & !3 != 0 {
            return Err(UNSUPPORTED);
        }
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        s.streams.events.insert(id, 0);
        // SAFETY: caller supplies a writable event handle slot.
        unsafe { out.write(std::ptr::without_provenance_mut(id)) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuEventRecord(event: Handle, stream: Handle) -> i32 {
    current(|s| {
        s.streams.validate(stream)?;
        let record = s
            .streams
            .events
            .get_mut(&(event as usize))
            .ok_or(INVALID_HANDLE)?;
        s.queue.borrow_mut().synchronize().map_err(error)?;
        s.streams.completed = s.streams.completed.checked_add(1).ok_or(UNSUPPORTED)?;
        *record = s.streams.completed;
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuEventQuery(event: Handle) -> i32 {
    current(|s| s.streams.complete(event))
}

#[unsafe(no_mangle)]
pub extern "C" fn cuEventSynchronize(event: Handle) -> i32 {
    cuEventQuery(event)
}

#[unsafe(no_mangle)]
pub extern "C" fn cuStreamWaitEvent(stream: Handle, event: Handle, flags: u32) -> i32 {
    current(|s| {
        if flags != 0 {
            return Err(UNSUPPORTED);
        }
        s.streams.validate(stream)?;
        s.streams.complete(event)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuEventDestroy_v2(event: Handle) -> i32 {
    current(|s| {
        s.streams
            .events
            .remove(&(event as usize))
            .map(|_| ())
            .ok_or(INVALID_HANDLE)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemcpyHtoDAsync_v2(
    dst: u64,
    src: *const c_void,
    bytes: usize,
    stream: Handle,
) -> i32 {
    current(|s| {
        s.streams.validate(stream)?;
        // SAFETY: same checked host pointer contract as the synchronous call.
        unsafe { s.transfer(dst, src.cast_mut(), bytes, true) }
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemcpyDtoHAsync_v2(
    dst: *mut c_void,
    src: u64,
    bytes: usize,
    stream: Handle,
) -> i32 {
    current(|s| {
        s.streams.validate(stream)?;
        // SAFETY: same checked host pointer contract as the synchronous call.
        unsafe { s.transfer(src, dst, bytes, false) }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemcpyDtoDAsync_v2(dst: u64, src: u64, bytes: usize, stream: Handle) -> i32 {
    match cuStreamQuery(stream) {
        0 => cuMemcpyDtoD_v2(dst, src, bytes),
        e => e,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn cuMemsetD8Async(dst: u64, value: u8, bytes: usize, stream: Handle) -> i32 {
    match cuStreamQuery(stream) {
        0 => cuMemsetD8_v2(dst, value, bytes),
        e => e,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuStreamGetId(stream: Handle, out: *mut u64) -> i32 {
    current(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        let id = s.streams.resolve(stream)?;
        // SAFETY: caller supplies a writable unsigned long long.
        unsafe { out.write(id as u64) };
        Ok(())
    })
}

pub(super) unsafe extern "C" fn resolve_stream(
    context: Handle,
    stream: Handle,
    out: *mut Handle,
) -> i32 {
    by_handle(context as usize, |_, s| {
        if out.is_null() {
            return Err(INVALID);
        }
        let token = s.streams.resolve(stream)?;
        // SAFETY: the observed callback receives a writable opaque handle slot.
        unsafe { out.write(std::ptr::without_provenance_mut(token)) };
        Ok(())
    })
}

pub(super) unsafe extern "C" fn stream_id(context: Handle, token: Handle, out: *mut u64) -> i32 {
    by_handle(context as usize, |_, s| {
        if out.is_null() {
            return Err(INVALID);
        }
        let id = token as usize;
        if !s.streams.flags.contains_key(&id)
            && s.streams.legacy.get() != Some(&id)
            && !s
                .streams
                .per_thread
                .borrow()
                .values()
                .any(|value| *value == id)
        {
            return Err(INVALID_HANDLE);
        }
        // SAFETY: the observed callback provides an eight-byte ID slot.
        unsafe { out.write(id as u64) };
        Ok(())
    })
}
