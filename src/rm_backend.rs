//! Pinned Linux Resource Manager transport recovered from owned NVML traces and
//! NVIDIA595.99.02 public nvos/class/control declarations. Owns real kernel RM
//! client/device/subdevice objects. Does not load NVIDIA userspace code.
use crate::linux_backend::DeviceInfo;
use crate::nvml_architecture::ArchitectureInfo;
use std::collections::BTreeMap;
use std::ffi::{c_int, c_ulong, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::size_of;
use std::os::fd::AsRawFd;

#[repr(C)]
#[derive(Default)]
struct Alloc {
    root: u32,
    parent: u32,
    new: u32,
    class: u32,
    params: u64,
    rights: u64,
    size: u32,
    flags: u32,
    status: u32,
    reserved: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Control {
    client: u32,
    object: u32,
    command: u32,
    flags: u32,
    params: u64,
    size: u32,
    status: u32,
}
#[repr(C)]
struct Free {
    root: u32,
    parent: u32,
    old: u32,
    status: u32,
}
#[repr(C)]
#[derive(Default)]
struct DeviceParams {
    device_id: u32,
    share: u32,
    target_client: u32,
    target_device: u32,
    flags: u32,
    reserved: u32,
    space_size: u64,
    start: u64,
    limit: u64,
    mode: u32,
    reserved_tail: u32,
}
#[derive(Debug)]
struct Device {
    object: u32,
    subdevice: u32,
    _file: File,
}
#[derive(Debug)]
pub(crate) struct RmClient {
    control: File,
    client: u32,
    devices: BTreeMap<u32, Device>,
    next_object: u32,
    thermal_targets: BTreeMap<u32, Result<u32, i32>>,
    clock_domains: BTreeMap<u32, crate::nvml_clock::ClockCache>,
    architectures: BTreeMap<u32, [u32; 4]>,
    gpfifo_selections: BTreeMap<u32, crate::cuda::GpfifoSelection>,
}
unsafe extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

fn os_status(error: io::Error) -> i32 {
    match error.raw_os_error() {
        Some(1 | 13) => 4,
        Some(2 | 6 | 19) => 9,
        _ => 999,
    }
}
pub(crate) fn invoke<T>(file: &File, number: u32, value: &mut T) -> Result<(), i32> {
    let request =
        (3u64 << 30) | ((size_of::<T>() as u64) << 16) | (u64::from(b'F') << 8) | u64::from(number);
    loop {
        // SAFETY: the fixed public RM structs have their declared C layouts;
        // embedded params point to live caller-owned storage until return.
        let result = unsafe {
            ioctl(
                file.as_raw_fd(),
                request as c_ulong,
                std::ptr::from_mut(value).cast::<c_void>(),
            )
        };
        if result >= 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted
            && !(number == 42 && error.raw_os_error() == Some(11))
        {
            // Ordinary RM controls: original0x13c100 retries EINTR/EAGAIN;
            // 0x13d7e0 converts other syscall failures to raw89 (NVML17).
            // Alloc/free/open paths retain their separately scoped mapping.
            return Err(if number == 42 { 17 } else { os_status(error) });
        }
    }
}
fn status(raw: u32) -> Result<(), i32> {
    if raw == 0 {
        Ok(())
    } else {
        Err(crate::nvml_memory::map_rm_status(raw))
    }
}

impl RmClient {
    /// Caller has strictly checked the kernel release on this control fd.
    pub(crate) fn new(control: File) -> Result<Self, i32> {
        let mut root = Alloc::default();
        invoke(&control, 43, &mut root)?;
        status(root.status)?;
        if root.new == 0 {
            return Err(999);
        }
        Ok(Self {
            control,
            client: root.new,
            devices: BTreeMap::new(),
            next_object: 0x1000,
            thermal_targets: BTreeMap::new(),
            clock_domains: BTreeMap::new(),
            architectures: BTreeMap::new(),
            gpfifo_selections: BTreeMap::new(),
        })
    }
    pub(crate) fn control<T>(&self, object: u32, command: u32, params: &mut T) -> Result<(), i32> {
        status(self.control_raw(object, command, params)?)
    }
    fn control_raw<T>(&self, object: u32, command: u32, params: &mut T) -> Result<u32, i32> {
        let mut block = Control {
            client: self.client,
            object,
            command,
            flags: 0,
            params: std::ptr::from_mut(params) as usize as u64,
            size: size_of::<T>() as u32,
            status: 0,
        };
        let initial = block;
        crate::rm_retry::control(
            |reset| {
                if reset {
                    block = initial;
                }
                invoke(&self.control, 42, &mut block)?;
                Ok(block.status)
            },
            crate::rm_retry::now,
            crate::rm_retry::delay,
        )
    }
    pub(crate) fn alloc<T>(&mut self, parent: u32, class: u32, params: &mut T) -> Result<u32, i32> {
        self.alloc_raw(parent, class, std::ptr::from_mut(params) as usize as u64)
    }

    pub(crate) fn alloc_usermode(&mut self, subdevice: u32) -> Result<u32, i32> {
        // Turing USERMODE_A takes no allocation parameters.
        self.alloc_raw(subdevice, 0xc461, 0)
    }

    fn alloc_raw(&mut self, parent: u32, class: u32, params: u64) -> Result<u32, i32> {
        let object = self.next_object;
        self.next_object = object.checked_add(1).ok_or(999)?;
        // Observed legacy NVML passes paramsSize0; the driver uses class layout.
        let mut block = Alloc {
            root: self.client,
            parent,
            new: object,
            class,
            params,
            ..Alloc::default()
        };
        invoke(&self.control, 43, &mut block)?;
        status(block.status)?;
        Ok(block.new)
    }
    pub(crate) fn free(&self, parent: u32, object: u32) -> Result<(), i32> {
        let mut block = Free {
            root: self.client,
            parent,
            old: object,
            status: 0,
        };
        invoke(&self.control, 41, &mut block)?;
        status(block.status)
    }
    fn attach(&mut self, info: &DeviceInfo) -> Result<u32, i32> {
        if let Some(device) = self.devices.get(&info.minor) {
            return Ok(device.subdevice);
        }
        // GET_ID_INFO_V2 selects kernel device/subdevice instances from GPU ID,
        // rather than assuming that either equals the device minor or index.
        let mut identity = [0u32; 8];
        identity[0] = info.gpu_id;
        self.control(self.client, 0x205, &mut identity)?;
        if identity[0] != info.gpu_id {
            return Err(999);
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!("/dev/nvidia{}", info.minor))
            .map_err(os_status)?;
        let mut control_fd = self.control.as_raw_fd();
        invoke(&file, 201, &mut control_fd)?;
        let mut params = DeviceParams {
            device_id: identity[2],
            ..DeviceParams::default()
        };
        let object = self.alloc(self.client, 0x80, &mut params)?;
        let subdevice = match self.alloc(object, 0x2080, &mut identity[3]) {
            Ok(value) => value,
            Err(error) => {
                let _ = self.free(self.client, object);
                return Err(error);
            }
        };
        self.devices.insert(
            info.minor,
            Device {
                object,
                subdevice,
                _file: file,
            },
        );
        Ok(subdevice)
    }
    fn architecture_reply(&mut self, device: &DeviceInfo) -> Result<[u32; 4], i32> {
        if let Some(reply) = self.architectures.get(&device.minor) {
            return Ok(*reply);
        }
        let subdevice = self.attach(device)?;
        let mut reply = [0; 4];
        self.control(subdevice, 0x20801701, &mut reply)?;
        self.architectures.insert(device.minor, reply);
        Ok(reply)
    }

    pub(crate) fn architecture_info(
        &mut self,
        device: &DeviceInfo,
    ) -> Result<ArchitectureInfo, i32> {
        self.architecture_reply(device)
            .map(ArchitectureInfo::from_response)
    }

    pub(crate) fn gpu_objects(&self, device: &DeviceInfo) -> Option<(u32, u32)> {
        self.devices
            .get(&device.minor)
            .map(|gpu| (gpu.object, gpu.subdevice))
    }

    pub(crate) fn root(&self) -> (u32, &File) {
        (self.client, &self.control)
    }

    pub(crate) fn gpfifo_selection(
        &mut self,
        device: &DeviceInfo,
    ) -> Result<crate::cuda::GpfifoSelection, i32> {
        use crate::cuda::GpfifoSelection;
        if let Some(selection) = self.gpfifo_selections.get(&device.minor) {
            return Ok(*selection);
        }
        let [architecture, implementation, ..] = self.architecture_reply(device)?;
        // The successful attachment above owns both the device and subdevice.
        let object = self.devices[&device.minor].object;
        let mut reply = [0u32; 201];
        self.control(object, 0x800292, &mut reply)?;
        let count = (reply[0] as usize).min(reply.len() - 1);
        let selection =
            GpfifoSelection::for_tu117(architecture, implementation, &reply[1..1 + count])
                .ok_or(3)?;
        self.gpfifo_selections.insert(device.minor, selection);
        Ok(selection)
    }

    fn fb_info<const N: usize>(
        &mut self,
        device: &DeviceInfo,
        indices: [u32; N],
        bar1: bool,
    ) -> Result<[u64; N], i32> {
        let object = self.attach(device)?;
        let mut params = [0u32; 257];
        params[0] = N as u32;
        for (i, index) in indices.iter().enumerate() {
            params[1 + 2 * i] = *index;
        }
        let raw = self.control_raw(object, 0x20801303, &mut params)?;
        if bar1 && raw == 0x40 {
            return Err(3);
        }
        status(raw)?;
        Ok(std::array::from_fn(|i| u64::from(params[2 + 2 * i]) << 10))
    }
    fn thermal_query(&self, object: u32, opcode: u32, operand: u32) -> Result<u32, i32> {
        // Six header words followed by32 eleven-word instructions. Send one.
        let mut params = [0u32; 358];
        params[0] = 1;
        params[2] = 44;
        params[3] = 3;
        params[5] = 1;
        params[8] = opcode;
        params[9] = operand;
        self.control(object, 0x20800513, &mut params)?;
        crate::nvml_temperature::instruction_status(params[7], params[6])?;
        Ok(params[if opcode == 0x100 { 9 } else { 10 }])
    }
    pub(crate) fn temperature(&mut self, device: &DeviceInfo) -> Result<u32, i32> {
        let object = self.attach(device)?;
        let target = if let Some(cached) = self.thermal_targets.get(&device.minor) {
            *cached
        } else {
            let result = crate::nvml_temperature::discover_gpu(|op, arg| {
                self.thermal_query(object, op, arg)
            });
            self.thermal_targets.insert(device.minor, result);
            result
        }?;
        crate::nvml_temperature::read_temperature(
            target,
            |op, arg| self.thermal_query(object, op, arg),
            || std::thread::sleep(std::time::Duration::from_millis(10)),
        )
    }
    fn clock_request(
        &self,
        object: u32,
        request: crate::nvml_clock::ClockRequest<'_>,
    ) -> Result<(), i32> {
        use crate::nvml_clock::ClockRequest;
        match request {
            ClockRequest::Supported(params) => self.control(object, 0x20809009, params),
            ClockRequest::Domain(params) => self.control(object, 0x20809064, params),
            ClockRequest::Frequency(params) => self.control(object, 0x20809004, params),
        }
    }
    pub(crate) fn clock_info(&mut self, device: &DeviceInfo, clock_type: u32) -> Result<u32, i32> {
        let object = self.attach(device)?;
        let mut cache = self.clock_domains.remove(&device.minor).unwrap_or_default();
        let result = cache.frequency(clock_type, |request| self.clock_request(object, request));
        self.clock_domains.insert(device.minor, cache);
        result
    }
    pub(crate) fn utilization(
        &mut self,
        device: &DeviceInfo,
    ) -> (i32, crate::nvml_utilization::NvmlUtilization) {
        use crate::nvml_utilization::{self, UtilizationRequest};
        let object = match self.attach(device) {
            Ok(object) => object,
            Err(status) => return (status, nvml_utilization::NvmlUtilization::default()),
        };
        let mut cache = self.clock_domains.remove(&device.minor).unwrap_or_default();
        let result = nvml_utilization::query(|request| match request {
            UtilizationRequest::Domain(kind, mask) => {
                *mask = cache
                    .domain(kind, &mut |request| self.clock_request(object, request))?
                    .mask;
                Ok(())
            }
            UtilizationRequest::Rates(params) => self.control(object, 0x2080a097, params),
        });
        self.clock_domains.insert(device.minor, cache);
        result
    }
    pub(crate) fn performance_state(&mut self, device: &DeviceInfo) -> Result<u32, i32> {
        let object = self.attach(device)?;
        let mut mask = 0u32;
        // Observed four-byte request, with the same 103-entry status mapping
        // as the memory path (jump table at original ELF VA 0x1cf124).
        self.control(object, 0x20802068, &mut mask)?;
        Ok(crate::nvml_performance::decode_pstate(mask))
    }
    pub(crate) fn memory_info(&mut self, device: &DeviceInfo) -> Result<[u64; 4], i32> {
        let [free, total, heap] = self.fb_info(device, [0x16, 0x8, 0x9], false)?;
        // Original arithmetic is unsigned. Preserve that rather than clamping.
        Ok([
            total,
            total.wrapping_sub(heap),
            free,
            heap.wrapping_sub(free),
        ])
    }
    pub(crate) fn bar1_info(&mut self, device: &DeviceInfo) -> Result<[u64; 3], i32> {
        let [total, free] = self.fb_info(device, [0x5, 0x1d], true)?;
        Ok([total, free, total.wrapping_sub(free)])
    }
}
impl Drop for RmClient {
    fn drop(&mut self) {
        // Match subdevice-before-device release and keep GPU fds alive while
        // freeing objects. Finally the owned client is freed (also recursive).
        for device in self.devices.values() {
            let _ = self.free(device.object, device.subdevice);
            let _ = self.free(self.client, device.object);
        }
        self.devices.clear();
        let _ = self.free(self.client, self.client);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_c_layouts_and_offsets() {
        assert_eq!(size_of::<Alloc>(), 48);
        assert_eq!(std::mem::offset_of!(Alloc, params), 16);
        assert_eq!(std::mem::offset_of!(Alloc, size), 32);
        assert_eq!(std::mem::offset_of!(Alloc, status), 40);
        assert_eq!(size_of::<Control>(), 32);
        assert_eq!(std::mem::offset_of!(Control, status), 28);
        assert_eq!(size_of::<Free>(), 16);
        assert_eq!(size_of::<DeviceParams>(), 56);
        assert_eq!(std::mem::offset_of!(DeviceParams, space_size), 24);
        assert_eq!(size_of::<[u32; 257]>(), 1028);
    }
}
