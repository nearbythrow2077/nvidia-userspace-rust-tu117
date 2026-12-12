//! Synchronous C5B5 operations on the compute channel's copy subchannel.
use super::{
    Allocation, Context, ContextDevice, ContextError, DeviceConnection, MapKind, Mapping,
    MemoryKind, RING_ENTRIES, Result, RmClient, USERD_OFFSET, cpu_map,
};
use crate::tu117_push::{EncodeError, PushBuffer};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{Ordering, fence};
use std::time::Duration;

const FENCE: usize = 4096;
const DOORBELL: usize = 0x90;

pub(super) struct Submission {
    mmio: Mapping,
    token: u32,
    pub(super) pending: Cell<bool>,
    bound: Cell<bool>,
}

impl Submission {
    pub(super) fn open(
        device: &DeviceConnection,
        handle: &mut Option<u32>,
        rm: &mut RmClient,
        channel: u32,
    ) -> Result<Self> {
        let usermode = rm
            .alloc_usermode(device.subdevice)
            .map_err(|e| ContextError::Resource("USERMODE_A", e))?;
        *handle = Some(usermode);
        let mmio = cpu_map(rm, device, usermode, 65536, MapKind::Usermode)?;
        let engine = rm
            .alloc(channel, 0xc5b5, &mut 0u32)
            .map_err(|e| ContextError::Resource("copy engine", e))?;
        let mut info = [engine, 0, 0, 0];
        rm.control(channel, 0x906f0101, &mut info)
            .map_err(|e| ContextError::Resource("copy class", e))?;
        if info[1] != 0xc5b5 {
            return Err(ContextError::UnsupportedDevice);
        }
        let mut token = 0u32;
        rm.control(channel, 0xc36f0108, &mut token)
            .map_err(|e| ContextError::Resource("work submit token", e))?;
        Ok(Self {
            mmio,
            token,
            pending: Cell::new(false),
            bound: Cell::new(false),
        })
    }
}

impl Context {
    /// Create a scheduled channel with the optional GR copy engine.
    pub fn create_for_copy(index: usize) -> Result<Self> {
        ContextDevice::connect(index, false)?.create(true)
    }

    /// Reserve private command and completion storage for synchronous copies.
    pub fn copy_queue(&self) -> Result<CopyQueue<'_>> {
        self.submission
            .as_ref()
            .ok_or(ContextError::InvalidContext)?;
        Ok(CopyQueue {
            buffer: self.allocate(MemoryKind::PinnedHost, FENCE + 4)?,
        })
    }

    /// Keep command storage for the lifetime of an API context handle.
    pub fn copy_queue_shared(self: &Rc<Self>) -> Result<CopyQueue<'static>> {
        self.submission
            .as_ref()
            .ok_or(ContextError::InvalidContext)?;
        Ok(CopyQueue {
            buffer: self.allocate_shared(MemoryKind::PinnedHost, FENCE + 4)?,
        })
    }
}

/// Serial, context-local copies only. No arbitrary command stream submission.
pub struct CopyQueue<'a> {
    buffer: Allocation<'a>,
}

impl CopyQueue<'_> {
    fn address(&self, allocation: &Allocation<'_>, offset: usize, bytes: u32) -> Result<u64> {
        if !std::ptr::eq(&*self.buffer.context, &*allocation.context) {
            return Err(ContextError::InvalidContext);
        }
        allocation.check(offset, bytes as usize)?;
        Ok(allocation.gpu_address() + offset as u64)
    }

    pub fn synchronize(&mut self) -> Result<()> {
        self.run(|_| Ok(()))
    }

    pub fn fill(
        &mut self,
        dst: &mut Allocation<'_>,
        offset: usize,
        value: u8,
        bytes: u32,
    ) -> Result<()> {
        let dst = self.address(dst, offset, bytes)?;
        self.run(|pb| pb.memset8(dst, value, bytes))
    }

    pub fn copy(
        &mut self,
        dst: &mut Allocation<'_>,
        dst_offset: usize,
        src: &Allocation<'_>,
        src_offset: usize,
        bytes: u32,
    ) -> Result<()> {
        let dst = self.address(dst, dst_offset, bytes)?;
        let src = self.address(src, src_offset, bytes)?;
        self.run(|pb| pb.copy(dst, src, bytes))
    }

    fn run(
        &mut self,
        encode: impl FnOnce(&mut PushBuffer) -> std::result::Result<(), EncodeError>,
    ) -> Result<()> {
        let state = self.buffer.context.submission.as_ref().unwrap();
        if state.pending.get() {
            return Err(ContextError::Timeout);
        }
        let ctx = &*self.buffer.context;
        let (_, put) = ctx.gpfifo_indices();
        if put >= RING_ENTRIES {
            return Err(ContextError::InvalidContext);
        }
        let mut pb = PushBuffer::default();
        if !state.bound.get() {
            pb.bind_compute();
            pb.bind_copy();
        }
        encode(&mut pb).map_err(ContextError::Encode)?;
        let base = self.buffer.gpu_address();
        pb.release(base + FENCE as u64, 1)
            .map_err(ContextError::Encode)?;
        let entry = pb.gpfifo_entry(base).map_err(ContextError::Encode)?;
        if std::mem::size_of_val(pb.words()) > FENCE {
            return Err(ContextError::InvalidSize);
        }
        self.buffer.write(FENCE, &[0; 4])?;
        for (i, word) in pb.words().iter().enumerate() {
            self.buffer.write(i * 4, &word.to_le_bytes())?;
        }
        let ring = self
            .buffer
            .context
            .cpu
            .as_ref()
            .unwrap()
            .ptr
            .cast::<u8>()
            .as_ptr();
        let state = self.buffer.context.submission.as_ref().unwrap();
        let mmio = state.mmio.ptr.cast::<u8>().as_ptr();
        let next = (put + 1) % RING_ENTRIES;
        state.pending.set(true);
        // SAFETY: the single producer has at most one outstanding entry.
        // PUT is range checked. Ring, USERD and the write-only USERMODE
        // aperture are page aligned and owned until the context is dropped.
        unsafe {
            ring.cast::<u64>().add(put as usize).write_volatile(entry);
            fence(Ordering::SeqCst);
            ring.add(USERD_OFFSET + 0x8c)
                .cast::<u32>()
                .write_volatile(next);
            fence(Ordering::SeqCst);
            mmio.add(DOORBELL).cast::<u32>().write_volatile(state.token);
            fence(Ordering::SeqCst);
        }
        // A failed wait poisons the entire context, including other queues.
        self.buffer
            .wait_for_word(FENCE, 1, Duration::from_secs(2))?;
        state.pending.set(false);
        state.bound.set(true);
        Ok(())
    }
}
