//! Native TU117 context resources for NVIDIA's Linux 595.112.07 kernel ABI.
//! The context owns one channel and its RM/UVM mappings.

mod memory;
mod submission;
pub use memory::{Allocation, MemoryKind};
use std::cell::RefCell;
pub use submission::CopyQueue;

use crate::linux_backend;
use crate::rm_backend::{RmClient, invoke};
use std::ffi::{c_ulong, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::ptr::NonNull;
use std::sync::{Arc, Mutex};

const RING_ENTRIES: u32 = 1024;
const USERD_OFFSET: usize = RING_ENTRIES as usize * 8;
const BACKING_SIZE: usize = 2 * 1024 * 1024;
const RING_GPU_ADDRESS: u64 = 0x2_0020_0000;

unsafe extern "C" {
    fn ioctl(fd: i32, request: c_ulong, ...) -> i32;
    fn mmap(
        start: *mut c_void,
        size: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: i64,
    ) -> *mut c_void;
    fn munmap(start: *mut c_void, size: usize) -> i32;
}

/// A failure during context resource creation. UVM status values are reported raw.
#[derive(Debug)]
pub enum ContextError {
    Driver(i32),
    UnsupportedDevice,
    InvalidDevice,
    InvalidSize,
    OutOfAddressSpace,
    OutOfBounds,
    Unaligned,
    Timeout,
    InvalidContext,
    Encode(crate::tu117_push::EncodeError),
    Io(&'static str, io::Error),
    Resource(&'static str, i32),
    Uvm(u32, u32),
}

impl From<crate::tu117_push::EncodeError> for ContextError {
    fn from(error: crate::tu117_push::EncodeError) -> Self {
        Self::Encode(error)
    }
}

type Result<T> = std::result::Result<T, ContextError>;

struct Mapping {
    ptr: NonNull<c_void>,
    size: usize,
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: this mapping is owned and unmapped once.
        unsafe { munmap(self.ptr.as_ptr(), self.size) };
    }
}

// Integer-only aligned storage for the fixed, versioned UAPI packets. Reserved
// fields and padding remain zero. Offsets are byte offsets from the C layouts.
#[repr(C, align(8))]
struct Packet<const N: usize>([u8; N]);

impl<const N: usize> Packet<N> {
    fn zeroed() -> Self {
        Self([0; N])
    }
    fn bytes(&mut self, offset: usize, bytes: &[u8]) {
        self.0[offset..offset + bytes.len()].copy_from_slice(bytes);
    }
    fn u32(&mut self, offset: usize, value: u32) {
        self.bytes(offset, &value.to_ne_bytes());
    }
    fn u64(&mut self, offset: usize, value: u64) {
        self.bytes(offset, &value.to_ne_bytes());
    }
    fn word(&self, offset: usize) -> u32 {
        u32::from_ne_bytes(self.0[offset..offset + 4].try_into().unwrap())
    }
    fn address(&self, offset: usize) -> u64 {
        u64::from_ne_bytes(self.0[offset..offset + 8].try_into().unwrap())
    }
}

fn open_device(path: &str) -> Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|error| ContextError::Io("open GPU device", error))
}

fn uvm_status<const N: usize>(
    fd: &File,
    operation: u32,
    params: &mut Packet<N>,
    status_offset: usize,
) -> Result<u32> {
    // SAFETY: the in/out packet is sized and aligned for the named UVM ioctl.
    let rc = unsafe {
        ioctl(
            fd.as_raw_fd(),
            c_ulong::from(operation),
            params.0.as_mut_ptr(),
        )
    };
    if rc < 0 {
        return Err(ContextError::Io("UVM ioctl", io::Error::last_os_error()));
    }
    Ok(params.word(status_offset))
}

fn uvm<const N: usize>(
    fd: &File,
    operation: u32,
    params: &mut Packet<N>,
    status_offset: usize,
) -> Result<()> {
    match uvm_status(fd, operation, params, status_offset)? {
        0 => Ok(()),
        status => Err(ContextError::Uvm(operation, status)),
    }
}

fn uuid_bytes(uuid: &str) -> Result<[u8; 16]> {
    let mut result = [0; 16];
    let digits = uuid
        .strip_prefix("GPU-")
        .ok_or(ContextError::UnsupportedDevice)?
        .replace('-', "");
    if digits.len() != 32 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ContextError::UnsupportedDevice);
    }
    let (pairs, _) = digits.as_bytes().as_chunks::<2>();
    for (byte, text) in result.iter_mut().zip(pairs) {
        *byte = u8::from_str_radix(std::str::from_utf8(text).unwrap(), 16).unwrap();
    }
    Ok(result)
}

#[derive(Clone, Copy)]
enum MapKind {
    Memory(MemoryKind),
    Usermode,
}

fn cpu_map(
    rm: &RmClient,
    owner: &DeviceConnection,
    memory: u32,
    size: usize,
    kind: MapKind,
) -> Result<Mapping> {
    let (client, control) = rm.root();
    // The vendor stages framebuffer maps on the GPU node with hSubDevice,
    // and system memory maps on a fresh control fd with hDevice.
    let (device, fd) = match kind {
        MapKind::Memory(MemoryKind::Device) | MapKind::Usermode => (
            owner.subdevice,
            open_device(&format!("/dev/nvidia{}", owner.minor))?,
        ),
        MapKind::Memory(MemoryKind::PinnedHost) => (owner.gpu, open_device("/dev/nvidiactl")?),
    };
    let (flags, prot) = match kind {
        MapKind::Usermode => (0x80002, 2), // write-only USERMODE
        MapKind::Memory(_) => (0xc0000, 3),
    };
    rm.control(client, 0xd01, &mut [memory, flags, 0])
        .map_err(|e| ContextError::Resource("query map type", e))?;

    // Linux wraps NVOS33_PARAMETERS with the fd of the pending CPU mapping.
    let mut params = Packet::<56>::zeroed();
    params.u32(0, client);
    params.u32(4, device);
    params.u32(8, memory);
    params.u64(24, size as u64);
    params.u32(44, flags);
    params.u32(48, fd.as_raw_fd() as u32);
    invoke(control, 0x4e, &mut params).map_err(|e| ContextError::Resource("stage GPU mmap", e))?;
    if params.word(40) != 0 {
        return Err(ContextError::Resource(
            "stage GPU mmap status",
            params.word(40) as i32,
        ));
    }

    // SAFETY: the driver staged this exact mapping on fd, at offset zero.
    let ptr = unsafe { mmap(std::ptr::null_mut(), size, prot, 1, fd.as_raw_fd(), 0) };
    if ptr as usize == usize::MAX {
        return Err(ContextError::Io(
            "mmap RM memory",
            io::Error::last_os_error(),
        ));
    }
    let ptr = NonNull::new(ptr).ok_or(ContextError::UnsupportedDevice)?;
    let mapping = Mapping { ptr, size };
    if !matches!(kind, MapKind::Memory(MemoryKind::Device)) {
        return Ok(mapping);
    }
    let mut update = Packet::<40>::zeroed();
    update.u32(0, client);
    update.u32(4, device);
    update.u32(8, memory);
    update.u64(16, params.address(32));
    update.u64(24, ptr.as_ptr() as u64);
    invoke(control, 0x5e, &mut update)
        .map_err(|e| ContextError::Resource("publish GPU mmap", e))?;
    if update.word(32) != 0 {
        return Err(ContextError::Resource(
            "publish GPU mmap status",
            update.word(32) as i32,
        ));
    }
    Ok(mapping)
}

fn backing_memory(owner: u32, size: u64, alignment: u64) -> Packet<128> {
    let mut memory = Packet::zeroed();
    memory.u32(0, owner);
    memory.u32(8, 0x1c101);
    memory.u32(24, 0x18000000);
    memory.u64(64, size);
    memory.u64(72, alignment);
    memory
}

fn register_gpu(uvm_fd: &File, uuid: &[u8; 16]) -> Result<()> {
    let mut params = Packet::<40>::zeroed();
    params.bytes(0, uuid);
    params.u32(24, u32::MAX); // No SMC partition reference.
    uvm(uvm_fd, 0x25, &mut params, 36)
}

/// Owns the TU117 device connection and keeps the GPU registered with UVM
/// while contexts on this device come and go.
#[derive(Clone)]
pub struct ContextDevice(Arc<DeviceConnection>);

struct DeviceConnection {
    _gpu_registration: Option<File>,
    info: linux_backend::DeviceInfo,
    rm: Mutex<RmClient>,
    uuid: [u8; 16],
    gpu: u32,
    subdevice: u32,
    minor: u32,
    channel_class: u32,
}

impl ContextDevice {
    /// Discover and open the requested physical device on the verified driver.
    pub fn open(index: usize) -> Result<Self> {
        Self::connect(index, true)
    }

    fn connect(index: usize, retain_registration: bool) -> Result<Self> {
        let session = linux_backend::connect(0).map_err(ContextError::Driver)?;
        let device = session
            .devices
            .get(index)
            .ok_or(ContextError::InvalidDevice)?;
        if session.driver_version != "595.112.07" || device.device_id != 0x1f95_10de {
            return Err(ContextError::UnsupportedDevice);
        }
        let uuid = uuid_bytes(&device.uuid)?;
        let choice = session
            .gpfifo_selection(index)
            .map_err(ContextError::Driver)?;
        crate::reject_if(
            choice.selected_class != 0xc46f,
            ContextError::UnsupportedDevice,
        )?;
        let rm = session
            .rm
            .into_inner()
            .map_err(|_| ContextError::Driver(999))?;
        let (gpu, subdevice) = rm.gpu_objects(device).ok_or(ContextError::InvalidDevice)?;
        let registration = if retain_registration {
            let registration = open_device("/dev/nvidia-uvm")?;
            uvm(&registration, 0x30000001, &mut Packet::<16>::zeroed(), 8)?;
            register_gpu(&registration, &uuid)?;
            Some(registration)
        } else {
            None
        };
        Ok(Self(Arc::new(DeviceConnection {
            _gpu_registration: registration,
            info: device.clone(),
            rm: Mutex::new(rm),
            uuid,
            gpu,
            subdevice,
            minor: device.minor,
            channel_class: choice.selected_class,
        })))
    }

    pub fn info(&self) -> &linux_backend::DeviceInfo {
        &self.0.info
    }

    pub fn uuid(&self) -> &[u8; 16] {
        &self.0.uuid
    }

    /// RM framebuffer heap, excluding the driver's reservation.
    pub fn heap_bytes(&self) -> Result<u64> {
        self.heap_info().map(|(_, total)| total)
    }

    /// Free and total bytes in the device's RM framebuffer heap.
    pub fn heap_info(&self) -> Result<(u64, u64)> {
        let mut rm = self.0.rm.lock().map_err(|_| ContextError::Driver(999))?;
        let [total, reserved, free, _] =
            rm.memory_info(self.info()).map_err(ContextError::Driver)?;
        Ok((
            free,
            total
                .checked_sub(reserved)
                .ok_or(ContextError::InvalidSize)?,
        ))
    }

    /// Create an isolated VA space and a fresh channel on this open device.
    pub fn create_context(&self) -> Result<Context> {
        self.create(false)
    }

    pub fn create_copy_context(&self) -> Result<Context> {
        self.create(true)
    }

    fn create(&self, enable_copy: bool) -> Result<Context> {
        let uvm_fd = open_device("/dev/nvidia-uvm")?;
        let mut context = Context {
            uvm_mm: None,
            uvm_fd: Some(uvm_fd),
            cpu: None,
            owner: Arc::clone(&self.0),
            va: None,
            group: None,
            usermode: None,
            submission: None,
            backing: None,
            ranges: RefCell::default(),
            deferred: RefCell::default(),
        };
        context.initialize(enable_copy)?;
        Ok(context)
    }
}

/// One owned TU117 hardware context with a compute channel, GPU VA space,
/// GPFIFO ring, and USERD backing.
pub struct Context {
    uvm_mm: Option<File>,
    uvm_fd: Option<File>,
    cpu: Option<Mapping>,
    owner: Arc<DeviceConnection>,
    va: Option<u32>,
    group: Option<u32>,
    usermode: Option<u32>,
    submission: Option<submission::Submission>,
    backing: Option<u32>,
    ranges: RefCell<memory::Ranges>,
    deferred: RefCell<Vec<u32>>,
}

impl Drop for Context {
    fn drop(&mut self) {
        // Flush UVM and its GPU mappings while the CPU map and RM objects live.
        drop(self.uvm_mm.take());
        drop(self.uvm_fd.take());
        drop(self.submission.take());
        drop(self.cpu.take());
        let rm = self
            .owner
            .rm
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(object) = self.usermode {
            let _ = rm.free(self.owner.subdevice, object);
        }
        for object in self.deferred.get_mut().drain(..) {
            let _ = rm.free(self.owner.gpu, object);
        }
        for object in [self.group, self.backing, self.va].into_iter().flatten() {
            let _ = rm.free(self.owner.gpu, object);
        }
    }
}

impl Context {
    /// Open the chosen physical device and create one isolated context.
    pub fn create(index: usize) -> Result<Self> {
        ContextDevice::connect(index, false)?.create_context()
    }

    fn initialize(&mut self, enable_copy: bool) -> Result<()> {
        let device = &*self.owner;
        let uvm_fd = self.uvm_fd.as_ref().expect("new context owns a UVM fd");
        uvm(uvm_fd, 0x30000001, &mut Packet::<16>::zeroed(), 8)?;
        let mm = open_device("/dev/nvidia-uvm")?;
        let mut init_mm = Packet::<8>::zeroed();
        init_mm.u32(0, uvm_fd.as_raw_fd() as u32);
        match uvm_status(&mm, 0x4b, &mut init_mm, 4)? {
            0 => self.uvm_mm = Some(mm),
            0x10006 => (), // NV_WARN_NOTHING_TO_DO
            status => return Err(ContextError::Uvm(0x4b, status)),
        }
        register_gpu(uvm_fd, &device.uuid)?;

        let mut rm = device.rm.lock().map_err(|_| ContextError::Driver(999))?;
        let mut va = Packet::<56>::zeroed();
        va.u32(4, 0x48);
        va.u64(40, 0x1000);
        let va = rm
            .alloc(device.gpu, 0x90f1, &mut va)
            .map_err(|e| ContextError::Resource("VA space", e))?;
        self.va = Some(va);
        let (client, control) = rm.root();
        let rm_fd = control.as_raw_fd() as u32;
        let mut register_va = Packet::<32>::zeroed();
        register_va.bytes(0, &device.uuid);
        register_va.u32(16, rm_fd);
        register_va.u32(20, client);
        register_va.u32(24, va);
        uvm(uvm_fd, 0x19, &mut register_va, 28)?;

        let group = rm
            .alloc(device.gpu, 0xa06c, &mut [0u32; 5])
            .map_err(|e| ContextError::Resource("channel group", e))?;
        self.group = Some(group);
        let share = rm
            .alloc(group, 0x9067, &mut [va, 1])
            .map_err(|e| ContextError::Resource("context share", e))?;
        let backing = rm
            .alloc(
                device.gpu,
                0x40,
                &mut backing_memory(client, BACKING_SIZE as u64, BACKING_SIZE as u64),
            )
            .map_err(|e| ContextError::Resource("GPFIFO/USERD backing", e))?;
        self.backing = Some(backing);
        self.cpu = Some(cpu_map(
            &rm,
            device,
            backing,
            BACKING_SIZE,
            MapKind::Memory(MemoryKind::Device),
        )?);

        memory::create_range(uvm_fd, RING_GPU_ADDRESS, BACKING_SIZE)?;
        memory::map_range(uvm_fd, &rm, device, backing, RING_GPU_ADDRESS, BACKING_SIZE)?;

        let mut channel = Packet::<368>::zeroed();
        channel.u32(4, backing);
        channel.u64(8, RING_GPU_ADDRESS);
        channel.u32(16, RING_ENTRIES);
        channel.u32(24, share);
        channel.u32(32, backing);
        channel.u64(64, USERD_OFFSET as u64);
        let handle = rm
            .alloc(group, device.channel_class, &mut channel)
            .map_err(|e| ContextError::Resource("GPFIFO channel", e))?;
        rm.alloc(handle, 0xc5c0, &mut 0u32)
            .map_err(|e| ContextError::Resource("compute engine", e))?;

        if enable_copy {
            self.submission = Some(submission::Submission::open(
                device,
                &mut self.usermode,
                &mut rm,
                handle,
            )?);
        }
        let mut register_channel = Packet::<56>::zeroed();
        register_channel.bytes(0, &device.uuid);
        register_channel.u32(16, rm_fd);
        register_channel.u32(20, client);
        register_channel.u32(24, handle);
        // UVM uses this separate VA window for the GR context's internal
        // resources. The class-c46f compute channel requires a nonempty range.
        register_channel.u64(32, 0x2_03c0_0000);
        register_channel.u64(40, 0x00c8_2000);
        uvm(uvm_fd, 0x1b, &mut register_channel, 48)?;
        if enable_copy {
            rm.control(group, 0xa06c0101, &mut [1u8, 0, 0])
                .map_err(|e| ContextError::Resource("schedule channel group", e))?;
        }

        Ok(())
    }

    /// Number of 8-byte entries in the mapped GPFIFO.
    pub const fn gpfifo_entries(&self) -> u32 {
        RING_ENTRIES
    }

    /// Byte offset of USERD within the shared GPFIFO/USERD allocation.
    pub const fn userd_offset(&self) -> usize {
        USERD_OFFSET
    }

    fn ring_ptr(&self) -> *mut u8 {
        let mapping = self.cpu.as_ref().expect("initialized context owns USERD");
        mapping.ptr.as_ptr().cast()
    }

    /// Read the GPFIFO GET and PUT words from the mapped Turing USERD.
    pub fn gpfifo_indices(&self) -> (u32, u32) {
        let userd = self.ring_ptr();
        // SAFETY: clc46f puts GET and PUT at aligned offsets 0x88 and 0x8c.
        // Both words are in the mapped allocation for the lifetime of self.
        unsafe {
            (
                userd.add(USERD_OFFSET + 0x88).cast::<u32>().read_volatile(),
                userd.add(USERD_OFFSET + 0x8c).cast::<u32>().read_volatile(),
            )
        }
    }
}
