//! Read-only NVIDIA Linux kernel backend for supported R595 releases.
//!
//! Static identity uses the public card-information ioctl and correlated kernel
//! metadata. Initialization now also owns a real RM client; memory queries lazily
//! allocate device/subdevice objects through the recovered RM transport.
//! No NVIDIA userspace library is loaded. Full original lifecycle/recovery and
//! Resource Manager side effects remain outside the currently proven subset.
use std::collections::BTreeMap;
use std::ffi::{c_int, c_ulong, c_void};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::mem::size_of;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::Mutex;

/// Reference release used to reconstruct and validate the userspace APIs.
pub const DRIVER_VERSION: &str = "595.99.02";
const SUPPORTED_DRIVER_VERSIONS: [&str; 2] = [DRIVER_VERSION, "595.112.07"];
const NV_MAX_DEVICES: usize = 32;
const ERROR_NO_PERMISSION: i32 = 4;
const ERROR_DRIVER_NOT_LOADED: i32 = 9;
const ERROR_LIB_RM_VERSION_MISMATCH: i32 = 18;
const ERROR_UNKNOWN: i32 = 999;

/// Physical GPU information joined from an actual driver ioctl and kernel files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub gpu_id: u32,
    pub pci_domain: u32,
    pub pci_bus: u32,
    pub pci_device: u32,
    pub pci_function: u32,
    pub minor: u32,
    /// NVML PCI encoding: device in high 16 bits, vendor in low 16 bits.
    pub device_id: u32,
    /// Subsystem device in high 16 bits, subsystem vendor in low 16 bits.
    pub subsystem_id: u32,
    pub uuid: String,
    pub name: String,
    pub vbios: String,
    /// NVML current bus spelling, with an eight-digit PCI domain.
    pub bus_id: String,
}

/// Keeps the real kernel control connection open through the NVML facade's life.
#[derive(Debug)]
pub struct DriverSession {
    pub devices: Vec<DeviceInfo>,
    pub(crate) driver_version: &'static str,
    pub(crate) rm: Mutex<crate::rm_backend::RmClient>,
}

impl DriverSession {
    pub(crate) fn architecture_info(
        &self,
        device: &DeviceInfo,
    ) -> Result<crate::nvml_architecture::ArchitectureInfo, i32> {
        self.rm
            .lock()
            .map_err(|_| ERROR_UNKNOWN)?
            .architecture_info(device)
    }

    /// Query RM and compute the recorded TU117 GPFIFO choice for a device index.
    ///
    /// Returns an NVML-style status on failure, including 3 for unverified
    /// hardware or no matching class. This query leaves channel allocation to
    /// the caller's CUDA driver.
    pub fn gpfifo_selection(&self, index: usize) -> Result<crate::cuda::GpfifoSelection, i32> {
        let device = self.devices.get(index).ok_or(2)?;
        self.rm
            .lock()
            .map_err(|_| ERROR_UNKNOWN)?
            .gpfifo_selection(device)
    }

    pub(crate) fn utilization(
        &self,
        device: &DeviceInfo,
    ) -> (i32, crate::nvml_utilization::NvmlUtilization) {
        match self.rm.lock() {
            Ok(mut rm) => rm.utilization(device),
            Err(_) => (999, crate::nvml_utilization::NvmlUtilization::default()),
        }
    }
    pub(crate) fn clock_info(&self, device: &DeviceInfo, clock_type: u32) -> Result<u32, i32> {
        self.rm
            .lock()
            .map_err(|_| 999)?
            .clock_info(device, clock_type)
    }
    pub(crate) fn performance_state(&self, device: &DeviceInfo) -> Result<u32, i32> {
        self.rm.lock().map_err(|_| 999)?.performance_state(device)
    }
    pub(crate) fn temperature(&self, device: &DeviceInfo) -> Result<u32, i32> {
        self.rm.lock().map_err(|_| 999)?.temperature(device)
    }
    pub(crate) fn memory_info(&self, device: &DeviceInfo) -> Result<[u64; 4], i32> {
        self.rm
            .lock()
            .map_err(|_| ERROR_UNKNOWN)?
            .memory_info(device)
    }
    pub(crate) fn bar1_info(&self, device: &DeviceInfo) -> Result<[u64; 3], i32> {
        self.rm.lock().map_err(|_| ERROR_UNKNOWN)?.bar1_info(device)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct PciInfo {
    domain: u32,
    bus: u8,
    slot: u8,
    function: u8,
    vendor_id: u16,
    device_id: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct CardInfo {
    valid: u8,
    pci_info: PciInfo,
    gpu_id: u32,
    interrupt_line: u16,
    reg_address: u64,
    reg_size: u64,
    fb_address: u64,
    fb_size: u64,
    minor_number: u32,
    dev_name: [u8; 10],
}

#[repr(C)]
struct ApiVersion {
    command: u32,
    reply: u32,
    version: [u8; 64],
}

unsafe extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

// Linux asm-generic ioctl encoding, independently checked by compiling the
// installed public NVIDIA C UAPI declarations. This backend targets Linux64.
const fn request(number: u32, size: usize) -> c_ulong {
    ((3u64 << 30) | ((size as u64) << 16) | ((b'F' as u64) << 8) | number as u64) as c_ulong
}
const VERSION_REQUEST: c_ulong = request(210, size_of::<ApiVersion>());
const CARD_REQUEST: c_ulong = request(200, size_of::<[CardInfo; NV_MAX_DEVICES]>());

fn io_error(error: &io::Error, missing_means_driver: bool) -> i32 {
    match error.raw_os_error() {
        Some(1 | 13) => ERROR_NO_PERMISSION,
        Some(6 | 19) => ERROR_DRIVER_NOT_LOADED,
        Some(2) if missing_means_driver => ERROR_DRIVER_NOT_LOADED,
        _ => ERROR_UNKNOWN,
    }
}

fn call_ioctl<T>(file: &File, command: c_ulong, argument: &mut T) -> Result<(), io::Error> {
    loop {
        // SAFETY: both accepted commands have C-verified argument layouts and a
        // mutable argument of the declared size; the borrowed fd remains open.
        let result = unsafe {
            ioctl(
                file.as_raw_fd(),
                command,
                std::ptr::from_mut(argument).cast::<c_void>(),
            )
        };
        if result >= 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

fn check_version(
    mut version_ioctl: impl FnMut(&mut ApiVersion) -> Result<(), io::Error>,
) -> Result<&'static str, i32> {
    let mut query = ApiVersion {
        command: u32::from(b'2'),
        reply: 0,
        version: [0; 64],
    };
    version_ioctl(&mut query).map_err(|error| io_error(&error, true))?;
    let end = query
        .version
        .iter()
        .position(|&b| b == 0)
        .ok_or(ERROR_UNKNOWN)?;
    if query.reply != 1 {
        return Err(ERROR_LIB_RM_VERSION_MISMATCH);
    }
    let version = SUPPORTED_DRIVER_VERSIONS
        .into_iter()
        .find(|version| version.as_bytes() == &query.version[..end])
        .ok_or(ERROR_LIB_RM_VERSION_MISMATCH)?;
    let mut strict = ApiVersion {
        command: 0,
        reply: 0,
        version: [0; 64],
    };
    strict.version[..version.len()].copy_from_slice(version.as_bytes());
    version_ioctl(&mut strict).map_err(|error| {
        if error.raw_os_error() == Some(22) {
            ERROR_LIB_RM_VERSION_MISMATCH
        } else {
            io_error(&error, true)
        }
    })?;
    if strict.reply != 1 {
        return Err(ERROR_LIB_RM_VERSION_MISMATCH);
    }
    Ok(version)
}

fn required<'a>(metadata: &'a BTreeMap<&str, &str>, key: &str) -> Result<&'a str, i32> {
    metadata
        .get(key)
        .copied()
        .filter(|value| !value.is_empty())
        .ok_or(ERROR_UNKNOWN)
}

fn parse_information<'a>(
    text: &'a str,
    bus: &str,
    minor: u32,
) -> Result<BTreeMap<&'a str, &'a str>, i32> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(':')
            && map.insert(key.trim(), value.trim()).is_some()
        {
            return Err(ERROR_UNKNOWN);
        }
    }
    if required(&map, "Bus Location")? != bus
        || required(&map, "Device Minor")?
            .parse::<u32>()
            .map_err(|_| ERROR_UNKNOWN)?
            != minor
    {
        return Err(ERROR_UNKNOWN);
    }
    Ok(map)
}

fn hex_identity(directory: &Path, name: &str) -> Result<u16, i32> {
    let text = fs::read_to_string(directory.join(name)).map_err(|error| io_error(&error, false))?;
    u16::from_str_radix(text.trim().strip_prefix("0x").ok_or(ERROR_UNKNOWN)?, 16)
        .map_err(|_| ERROR_UNKNOWN)
}

fn valid_uuid(uuid: &str) -> bool {
    let Some(body) = uuid.strip_prefix("GPU-") else {
        return false;
    };
    body.len() == 36
        && body.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn metadata(card: &CardInfo) -> Result<DeviceInfo, i32> {
    let pci = card.pci_info;
    if pci.vendor_id != 0x10de || pci.function > 7 || pci.slot > 31 || card.valid != 1 {
        return Err(ERROR_UNKNOWN);
    }
    let bus = format!(
        "{:04x}:{:02x}:{:02x}.{:x}",
        pci.domain, pci.bus, pci.slot, pci.function
    );
    let information = fs::read_to_string(format!("/proc/driver/nvidia/gpus/{bus}/information"))
        .map_err(|error| io_error(&error, false))?;
    let info = parse_information(&information, &bus, card.minor_number)?;
    let uuid = required(&info, "GPU UUID")?;
    if !valid_uuid(uuid) {
        return Err(ERROR_UNKNOWN);
    }
    let name = required(&info, "Model")?;
    let vbios = required(&info, "Video BIOS")?;
    let sys_path = format!("/sys/bus/pci/devices/{bus}");
    let sys = Path::new(&sys_path);
    if hex_identity(sys, "vendor")? != pci.vendor_id
        || hex_identity(sys, "device")? != pci.device_id
    {
        return Err(ERROR_UNKNOWN);
    }
    let subsystem_vendor = hex_identity(sys, "subsystem_vendor")?;
    let subsystem_device = hex_identity(sys, "subsystem_device")?;
    Ok(DeviceInfo {
        gpu_id: card.gpu_id,
        pci_domain: pci.domain,
        pci_bus: u32::from(pci.bus),
        pci_device: u32::from(pci.slot),
        pci_function: u32::from(pci.function),
        minor: card.minor_number,
        device_id: (u32::from(pci.device_id) << 16) | u32::from(pci.vendor_id),
        subsystem_id: (u32::from(subsystem_device) << 16) | u32::from(subsystem_vendor),
        uuid: uuid.to_owned(),
        name: name.to_owned(),
        vbios: vbios.to_ascii_uppercase(),
        bus_id: format!(
            "{:08X}:{:02X}:{:02X}.{:X}",
            pci.domain, pci.bus, pci.slot, pci.function
        ),
    })
}

/// Establish a real driver connection and enumerate with the public read-only UAPI.
///
/// Unknown flag bits are accepted. NO_ATTACH(2) exposes an empty device inventory,
/// matching initialized count and lookup probes on the recorded host. A real RM
/// root is owned by initialization; memory queries lazily allocate GPU objects.
/// A physically empty host and NO_GPUS(1) policy remain unverified. Card ordering
/// is device-minor order; multi-GPU NVML ordering is unproved.
pub fn connect(flags: u32) -> Result<DriverSession, i32> {
    if size_of::<CardInfo>() != 72 || size_of::<ApiVersion>() != 72 || size_of::<PciInfo>() != 12 {
        return Err(ERROR_UNKNOWN);
    }
    let control = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/nvidiactl")
        .map_err(|error| io_error(&error, true))?;
    let driver_version = check_version(|query| call_ioctl(&control, VERSION_REQUEST, query))?;
    if flags & 2 != 0 {
        return Ok(DriverSession {
            devices: Vec::new(),
            driver_version,
            rm: Mutex::new(crate::rm_backend::RmClient::new(control)?),
        });
    }
    // Zeroing padding as well as fields avoids exposing uninitialized bytes to
    // copy_from_user. Every bit pattern is valid for these integer-only structs.
    let mut cards: [CardInfo; NV_MAX_DEVICES] = unsafe { std::mem::zeroed() };
    call_ioctl(&control, CARD_REQUEST, &mut cards).map_err(|error| io_error(&error, true))?;
    let mut devices = cards
        .iter()
        .filter(|card| card.valid != 0)
        .map(metadata)
        .collect::<Result<Vec<_>, _>>()?;
    devices.sort_by_key(|device| device.minor);
    if devices
        .windows(2)
        .any(|pair| pair[0].minor == pair[1].minor)
        || devices.iter().enumerate().any(|(i, device)| {
            devices[..i]
                .iter()
                .any(|other| other.bus_id == device.bus_id || other.uuid == device.uuid)
        })
    {
        return Err(ERROR_UNKNOWN);
    }
    Ok(DriverSession {
        devices,
        driver_version,
        rm: Mutex::new(crate::rm_backend::RmClient::new(control)?),
    })
}

/// Convenience inventory; callers needing lifecycle retention should use connect.
pub fn discover() -> Result<Vec<DeviceInfo>, i32> {
    connect(0).map(|session| session.devices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of};

    #[test]
    fn matches_compiled_public_c_uapi_layout() {
        assert_eq!(size_of::<PciInfo>(), 12);
        assert_eq!(size_of::<CardInfo>(), 72);
        assert_eq!(align_of::<CardInfo>(), 8);
        assert_eq!(offset_of!(CardInfo, pci_info), 4);
        assert_eq!(offset_of!(CardInfo, gpu_id), 16);
        assert_eq!(offset_of!(CardInfo, interrupt_line), 20);
        assert_eq!(offset_of!(CardInfo, reg_address), 24);
        assert_eq!(offset_of!(CardInfo, reg_size), 32);
        assert_eq!(offset_of!(CardInfo, fb_address), 40);
        assert_eq!(offset_of!(CardInfo, fb_size), 48);
        assert_eq!(offset_of!(CardInfo, minor_number), 56);
        assert_eq!(offset_of!(CardInfo, dev_name), 60);
        assert_eq!(offset_of!(PciInfo, vendor_id), 8);
        assert_eq!(offset_of!(PciInfo, device_id), 10);
        assert_eq!(VERSION_REQUEST, 0xc04846d2);
        assert_eq!(CARD_REQUEST, 0xc90046c8);
    }

    #[test]
    fn strictly_checks_the_kernel_reported_release() {
        for version in ["595.99.02", "595.112.07"] {
            for accepted in [false, true] {
                let mut commands = Vec::new();
                let result = check_version(|query| {
                    commands.push(query.command);
                    if query.command == u32::from(b'2') {
                        query.version[..version.len()].copy_from_slice(version.as_bytes());
                        query.reply = 1;
                    } else {
                        assert_eq!(&query.version[..version.len()], version.as_bytes());
                        assert_eq!(query.version[version.len()], 0);
                        query.reply = u32::from(accepted);
                    }
                    Ok(())
                });
                assert_eq!(commands, [u32::from(b'2'), 0]);
                assert_eq!(
                    result,
                    accepted
                        .then_some(version)
                        .ok_or(ERROR_LIB_RM_VERSION_MISMATCH)
                );
            }
        }
    }

    #[test]
    fn rejects_an_unlisted_release_before_strict_check() {
        let result = check_version(|query| {
            assert_eq!(query.command, u32::from(b'2'));
            let version = b"595.112.08";
            query.version[..version.len()].copy_from_slice(version);
            query.reply = 1;
            Ok(())
        });
        assert_eq!(result, Err(ERROR_LIB_RM_VERSION_MISMATCH));
    }

    #[test]
    fn rejects_metadata_for_a_different_actual_card() {
        let info = "Model: NVIDIA Test\nGPU UUID: GPU-b75db427-27a3-be68-c44e-fdb9b343a7db\nVideo BIOS: 90.17.4c.00.1d\nBus Location: 0000:01:00.0\nDevice Minor: 0\n";
        assert!(parse_information(info, "0000:01:00.0", 0).is_ok());
        assert!(parse_information(info, "0000:02:00.0", 0).is_err());
        assert!(parse_information(info, "0000:01:00.0", 1).is_err());
        assert!(
            parse_information(&(info.to_owned() + "Device Minor: 1\n"), "0000:01:00.0", 0).is_err()
        );
    }

    #[test]
    fn exact_uuid_shape_and_errno_classes() {
        assert!(valid_uuid("GPU-b75db427-27a3-be68-c44e-fdb9b343a7db"));
        assert!(!valid_uuid("GPU-invalid"));
        assert!(!valid_uuid("GPU-b75db427-27a3-be68-c44e-fdb9b343a7dz"));
        assert_eq!(io_error(&io::Error::from_raw_os_error(2), true), 9);
        assert_eq!(io_error(&io::Error::from_raw_os_error(13), true), 4);
        assert_eq!(io_error(&io::Error::from_raw_os_error(1), true), 4);
        assert_eq!(io_error(&io::Error::from_raw_os_error(22), true), 999);
    }
}
