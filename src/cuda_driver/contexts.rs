//! Single-device context ownership, separate from current-context bindings.
use super::*;

#[derive(Default)]
struct Registry {
    sessions: BTreeMap<usize, Session>,
    stack: Vec<usize>,
    primary: Option<usize>,
    retains: usize,
}

thread_local! {
    static STATE: RefCell<Registry> = RefCell::default();
}

fn with_state(call: impl FnOnce(&mut Registry) -> Result<()>) -> i32 {
    if DEVICE.get().is_none() {
        return NOT_INITIALIZED;
    }
    // Cudart's exit handler can run after Rust TLS destruction.
    STATE
        .try_with(|state| {
            status((|| {
                let mut state = state.try_borrow_mut().map_err(|_| BAD_CONTEXT)?;
                call(&mut state)
            })())
        })
        .unwrap_or(4) // CUDA_ERROR_DEINITIALIZED
}

pub(super) fn current(call: impl FnOnce(&mut Session) -> Result<()>) -> i32 {
    with_state(|s| {
        let id = s.stack.last().ok_or(BAD_CONTEXT)?;
        call(s.sessions.get_mut(id).ok_or(BAD_CONTEXT)?)
    })
}

pub(super) fn by_handle(id: usize, call: impl FnOnce(usize, &mut Session) -> Result<()>) -> i32 {
    with_state(|s| {
        let id = if id == 0 {
            *s.stack.last().ok_or(BAD_CONTEXT)?
        } else {
            id
        };
        call(id, s.sessions.get_mut(&id).ok_or(BAD_CONTEXT)?)
    })
}

impl Registry {
    fn create(&mut self) -> Result<usize> {
        let connection = DEVICE.get().ok_or(NOT_INITIALIZED)?;
        let ctx = Rc::new(connection.create_copy_context().map_err(error)?);
        let queue = RefCell::new(ctx.copy_queue_shared().map_err(error)?);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        self.sessions.insert(
            id,
            Session {
                context_id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
                context: ctx,
                queue,
                device: BTreeMap::new(),
                host: BTreeMap::new(),
                modules: BTreeMap::new(),
                libraries: BTreeMap::new(),
                scratch: None,
                streams: Default::default(),
                vmm: Default::default(),
                storage: BTreeMap::new(),
            },
        );
        Ok(id)
    }

    fn remove(&mut self, id: usize) -> Result<()> {
        self.sessions.remove(&id).ok_or(BAD_CONTEXT)?;
        self.stack.retain(|x| *x != id);
        Ok(())
    }

    fn check(&self, id: usize) -> Result<usize> {
        self.sessions
            .contains_key(&id)
            .then_some(id)
            .ok_or(BAD_CONTEXT)
    }
}

type Handle = *mut c_void;
unsafe fn write(out: *mut Handle, id: usize) {
    // SAFETY: all callers check the output slot. Tokens are never dereferenced.
    unsafe { out.write(std::ptr::without_provenance_mut(id)) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuCtxCreate_v2(out: *mut Handle, flags: u32, device: i32) -> i32 {
    with_state(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        if device != 0 {
            return Err(BAD_DEVICE);
        }
        if flags & !8 != 0 {
            return Err(UNSUPPORTED);
        }
        let id = s.create()?;
        s.stack.push(id);
        unsafe { write(out, id) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuCtxDestroy_v2(handle: Handle) -> i32 {
    with_state(|s| {
        if s.primary == Some(handle as usize) {
            return Err(BAD_CONTEXT);
        }
        s.remove(handle as usize)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuCtxGetCurrent(out: *mut Handle) -> i32 {
    with_state(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        unsafe { write(out, s.stack.last().copied().unwrap_or(0)) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuCtxSetCurrent(handle: Handle) -> i32 {
    with_state(|s| {
        if handle.is_null() {
            s.stack.pop();
        } else {
            let id = s.check(handle as usize)?;
            if let Some(top) = s.stack.last_mut() {
                *top = id;
            } else {
                s.stack.push(id);
            }
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuCtxGetDevice(out: *mut i32) -> i32 {
    current(|_| {
        if out.is_null() {
            return Err(INVALID);
        }
        // SAFETY: single physical device, caller supplies writable ordinal.
        unsafe { out.write(0) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuCtxPushCurrent_v2(handle: Handle) -> i32 {
    with_state(|s| {
        let id = s.check(handle as usize)?;
        s.stack.push(id);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuCtxPopCurrent_v2(out: *mut Handle) -> i32 {
    with_state(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        let id = s.stack.pop().ok_or(BAD_CONTEXT)?;
        unsafe { write(out, id) };
        Ok(())
    })
}

pub(super) unsafe fn primary(out: *mut Handle, device: i32, retain: bool) -> i32 {
    with_state(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        if device != 0 {
            return Err(BAD_DEVICE);
        }
        let id = match s.primary {
            Some(id) => id,
            None => {
                let id = s.create()?;
                s.primary = Some(id);
                id
            }
        };
        if retain {
            s.retains += 1;
        }
        unsafe { write(out, id) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuDevicePrimaryCtxRetain(out: *mut Handle, device: i32) -> i32 {
    // SAFETY: original primary context ABI.
    unsafe { primary(out, device, true) }
}

#[unsafe(no_mangle)]
pub extern "C" fn cuDevicePrimaryCtxRelease(device: i32) -> i32 {
    with_state(|s| {
        if device != 0 {
            return Err(BAD_DEVICE);
        }
        s.retains = s.retains.checked_sub(1).ok_or(BAD_CONTEXT)?;
        if s.retains == 0 {
            let id = s.primary.take().ok_or(BAD_CONTEXT)?;
            s.remove(id)?;
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuDevicePrimaryCtxRelease_v2(device: i32) -> i32 {
    cuDevicePrimaryCtxRelease(device)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuCtxGetId(handle: Handle, output: *mut u64) -> i32 {
    by_handle(handle as usize, |_, session| {
        if output.is_null() {
            return Err(INVALID);
        }
        // SAFETY: the caller supplies storage for an unsigned long long.
        unsafe { output.write(session.context_id) };
        Ok(())
    })
}
