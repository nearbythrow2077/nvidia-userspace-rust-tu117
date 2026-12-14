//! Context-owned, SM75 modules. Keep the image for later launch.
use super::*;
use crate::{cubin, ptx, tu117_push::compute::Grid};
use std::ffi::{CStr, OsStr, c_char};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

const INVALID_IMAGE: i32 = 200;
const INVALID_HANDLE: i32 = 400;

type GlobalStorage = Option<RefCell<Buffer>>;

pub(super) struct Module {
    image: Vec<u8>,
    pub(super) globals: GlobalStorage,
    functions: BTreeMap<usize, Function>,
}

struct Function {
    name: String,
    resident: Option<Resident>,
    dynamic_limit: Option<u32>,
}

/// Cached for one function and dropped on module unload or context teardown.
/// No pointers into the input image or caller's argument array are retained.
struct Resident {
    buffer: Buffer,
    template: Grid,
    max_threads: u32,
    arguments: Vec<std::ops::Range<usize>>,
    bank: Vec<u8>,
}

impl Resident {
    fn upload(
        context: &Rc<Context>,
        kernel: cubin::Kernel<'_>,
        storage: &mut GlobalStorage,
    ) -> Result<Self> {
        if kernel
            .argument_ranges()
            .first()
            .is_none_or(|r| r.start < 0x160)
        {
            return Err(UNSUPPORTED);
        }
        let program_bytes = u32::try_from(kernel.text.len()).map_err(|_| INVALID_IMAGE)?;
        // Bank zero has a 64 KiB range. Leave 4 KiB mapped past the program.
        let code = 65536 + kernel.constant2.len().next_multiple_of(256);
        let mut buffer = context
            .allocate_shared(MemoryKind::Device, code + kernel.text.len() + 4096)
            .map_err(error)?;
        if !kernel.constant2.is_empty() {
            buffer.write(65536, kernel.constant2).map_err(error)?;
        }
        if let Some(globals) = &kernel.globals {
            let address = global_address(context, storage, globals.data)?;
            let mut program = kernel.text.to_vec();
            globals
                .relocate(&mut program, address)
                .map_err(|_| INVALID_IMAGE)?;
            buffer.write(code, &program).map_err(error)?;
        } else {
            buffer.write(code, kernel.text).map_err(error)?;
        }
        let max_threads = kernel.max_threads.unwrap_or(1024);
        let registers = kernel.registers;
        let shared_bytes = kernel.shared_bytes;
        let constant2 = (!kernel.constant2.is_empty())
            .then_some((buffer.gpu_address() + 65536, kernel.constant2.len() as u32));
        let (bank, arguments) = kernel.into_parameters();
        let template = Grid {
            blocks: [1; 3],
            threads: [1; 3],
            registers,
            shared_bytes,
            program: buffer.gpu_address() + code as u64,
            program_bytes,
            constant: buffer.gpu_address(),
            constant_bytes: bank.len() as u32,
            constant2,
        };
        Ok(Self {
            buffer,
            template,
            max_threads,
            bank,
            arguments,
        })
    }
}

impl Module {
    fn load(path: &Path) -> Result<Self> {
        let data = std::fs::read(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => 301,
            _ => 304,
        })?;
        let image = if data.starts_with(b"\x7fELF") {
            data
        } else {
            let source = std::str::from_utf8(&data).map_err(|_| INVALID_IMAGE)?;
            if !source.trim_start().starts_with(".version") {
                return Err(UNSUPPORTED);
            }
            ptx::assemble_sm75(Path::new("/usr/bin/ptxas"), source, 3).map_err(|err| match err {
                ptx::AssembleError::Rejected { .. } => 218,
                _ => UNSUPPORTED,
            })?
        };
        Self::from_image(image)
    }

    fn from_image(image: Vec<u8>) -> Result<Self> {
        let names = cubin::entries(&image).map_err(|err| match err {
            cubin::Error::Unsupported => UNSUPPORTED,
            _ => INVALID_IMAGE,
        })?;
        let functions = names
            .into_iter()
            .map(|name| {
                (
                    NEXT.fetch_add(1, Ordering::Relaxed),
                    Function {
                        name: name.to_owned(),
                        resident: None,
                        dynamic_limit: None,
                    },
                )
            })
            .collect();
        Ok(Self {
            image,
            functions,
            globals: None,
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuModuleLoad(out: *mut *mut c_void, file: *const c_char) -> i32 {
    current(|session| {
        if out.is_null() || file.is_null() {
            return Err(INVALID);
        }
        // SAFETY: CUDA requires a readable NUL-terminated filename.
        let file = unsafe { CStr::from_ptr(file) };
        let module = Module::load(Path::new(OsStr::from_bytes(file.to_bytes())))?;
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        session.modules.insert(id, module);
        // SAFETY: checked caller output slot holds an opaque token.
        unsafe { out.write(std::ptr::without_provenance_mut(id)) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuModuleUnload(handle: *mut c_void) -> i32 {
    current(|session| {
        session
            .modules
            .remove(&(handle as usize))
            .ok_or(INVALID_HANDLE)?;
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuModuleGetFunction(
    out: *mut *mut c_void,
    handle: *mut c_void,
    name: *const c_char,
) -> i32 {
    current(|session| {
        if out.is_null() || name.is_null() {
            return Err(INVALID);
        }
        let module = session
            .modules
            .get(&(handle as usize))
            .ok_or(INVALID_HANDLE)?;
        // SAFETY: the caller supplies a NUL-terminated symbol name.
        let requested = unsafe { CStr::from_ptr(name) }.to_bytes();
        let (&id, _) = module
            .functions
            .iter()
            .find(|(_, f)| f.name.as_bytes() == requested)
            .ok_or(500)?;
        // SAFETY: the output slot receives the same token for repeated lookup.
        unsafe { out.write(std::ptr::without_provenance_mut(id)) };
        Ok(())
    })
}

fn global_address(context: &Rc<Context>, storage: &mut GlobalStorage, data: &[u8]) -> Result<u64> {
    if storage.is_none() {
        let mut allocation = context
            .allocate_shared(MemoryKind::Device, data.len())
            .map_err(error)?;
        allocation.write(0, data).map_err(error)?;
        *storage = Some(RefCell::new(allocation));
    }
    Ok(storage
        .as_ref()
        .ok_or(INVALID_IMAGE)?
        .borrow()
        .gpu_address())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuModuleGetGlobal_v2(
    ptr: *mut u64,
    size: *mut usize,
    handle: *mut c_void,
    name: *const c_char,
) -> i32 {
    current(|s| {
        if name.is_null() {
            return Err(INVALID);
        }
        let module = s
            .modules
            .get_mut(&(handle as usize))
            .ok_or(INVALID_HANDLE)?;
        // SAFETY: CUDA callers provide a NUL-terminated name.
        let name = unsafe { CStr::from_ptr(name) }.to_bytes();
        let (data, range) = cubin::global(&module.image, name).map_err(|e| match e {
            cubin::Error::MissingSection => 500,
            _ => UNSUPPORTED,
        })?;
        let address = global_address(&s.context, &mut module.globals, data)?;
        // SAFETY: optional output slots are writable when present.
        if !ptr.is_null() {
            unsafe { ptr.write(address + range.start as u64) };
        }
        if !size.is_null() {
            unsafe { size.write(range.len()) };
        }
        Ok(())
    })
}

fn lookup_function(
    modules: &mut BTreeMap<usize, Module>,
    function: *mut c_void,
) -> Result<(&[u8], &mut Function, &mut GlobalStorage)> {
    // Both loaders allocate all function IDs under the registry lock,
    // immediately followed by the owning module ID. The first higher module
    // is the only possible owner. Check membership even after unload.
    let id = function as usize;
    let (_, module) = modules.range_mut(id..).next().ok_or(INVALID_HANDLE)?;
    let entry = module.functions.get_mut(&id).ok_or(INVALID_HANDLE)?;
    Ok((&module.image, entry, &mut module.globals))
}

#[unsafe(no_mangle)]
pub extern "C" fn cuFuncSetAttribute(function: *mut c_void, attr: i32, value: i32) -> i32 {
    current(|session| {
        let (image, entry, _) = lookup_function(&mut session.modules, function)?;
        if attr != 8 {
            return Err(UNSUPPORTED);
        }
        let kernel = cubin::Kernel::parse(image, &entry.name).map_err(|_| UNSUPPORTED)?;
        let size = u32::try_from(value).map_err(|_| INVALID)?;
        if size > 65536 - kernel.shared_bytes {
            return Err(INVALID);
        }
        entry.dynamic_limit = Some(size);
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuFuncGetAttribute(
    out: *mut i32,
    attr: i32,
    function: *mut c_void,
) -> i32 {
    current(|session| {
        if out.is_null() {
            return Err(INVALID);
        }
        let (image, entry, _) = lookup_function(&mut session.modules, function)?;
        let kernel = cubin::Kernel::parse(image, &entry.name).map_err(|_| UNSUPPORTED)?;
        let regs = i32::from(kernel.registers);
        let value = match attr {
            // Supported simple, unlinked TU117 kernels use bank zero and
            // have no private frame or clusters.
            0 => kernel
                .max_threads
                .unwrap_or(32 * resident_warps(kernel.registers)?) as i32,
            1 => kernel.shared_bytes as i32,
            2..=3 => 0,
            4 => regs,
            5 => i32::from(image[50]), // virtual architecture in e_flags
            6 => i32::from(image[48]),
            7 => 0, // default cache mode
            8 => entry.dynamic_limit.unwrap_or(49152 - kernel.shared_bytes) as i32,
            9 => -1, // default carveout
            10..=15 => 0,
            _ => return Err(UNSUPPORTED),
        };
        // SAFETY: CUDA requires a writable int output slot.
        unsafe { out.write(value) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuLaunchKernel(
    function: *mut c_void,
    gx: u32,
    gy: u32,
    gz: u32,
    bx: u32,
    by: u32,
    bz: u32,
    shared: u32,
    stream: *mut c_void,
    params: *const *const u8,
    extra: *const *const u8,
) -> i32 {
    use crate::tu117_push::compute::{LOCAL_BYTES, SPAN_BYTES};
    current(|session| {
        session.streams.validate(stream)?;
        if !extra.is_null() {
            return Err(UNSUPPORTED);
        }
        if params.is_null() {
            return Err(INVALID);
        }
        let (image, entry, storage) = lookup_function(&mut session.modules, function)?;
        if entry.resident.is_none() {
            let kernel = cubin::Kernel::parse(image, &entry.name).map_err(|_| INVALID_IMAGE)?;
            entry.resident = Some(Resident::upload(&session.context, kernel, storage)?);
        }
        let resident = entry.resident.as_mut().ok_or(INVALID_HANDLE)?;
        let threads = bx
            .checked_mul(by)
            .and_then(|xy| xy.checked_mul(bz))
            .ok_or(INVALID)?;
        let static_bytes = resident.template.shared_bytes;
        if threads > resident.max_threads
            || shared > entry.dynamic_limit.unwrap_or(49152 - static_bytes)
        {
            return Err(INVALID);
        }
        if shared + static_bytes > 49152 {
            return Err(UNSUPPORTED);
        }
        let grid = Grid {
            blocks: [gx, gy, gz],
            threads: [bx, by, bz],
            shared_bytes: static_bytes + shared,
            ..resident.template
        };
        // All submissions are synchronous. Every argument and grid field
        // is replaced before reusing the bank for a subsequent launch.
        for (index, range) in resident.arguments.iter().enumerate() {
            // SAFETY: kernelParams must supply one readable cell of the
            // validated cubin width for each argument.
            let ptr = unsafe { params.add(index).read() };
            if ptr.is_null() {
                return Err(INVALID);
            }
            let value = unsafe { std::slice::from_raw_parts(ptr, range.len()) };
            resident.bank[range.clone()].copy_from_slice(value);
        }
        grid.set_parameters_with_dynamic(&mut resident.bank, shared)
            .map_err(|_| INVALID)?;
        resident.buffer.write(0, &resident.bank).map_err(error)?;
        if session.scratch.is_none() {
            session.scratch = Some(
                session
                    .context
                    .device_buffer((SPAN_BYTES + LOCAL_BYTES + 256) as usize)
                    .map_err(error)?,
            );
        }
        session
            .queue
            .borrow_mut()
            .launch(&grid, session.scratch.as_mut().ok_or(BAD_CONTEXT)?)
            .map_err(error)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuModuleGetLoadingMode(out: *mut i32) -> i32 {
    if DEVICE.get().is_none() {
        return NOT_INITIALIZED;
    }
    if out.is_null() {
        return INVALID;
    }
    // SAFETY: caller supplies a writable CUmoduleLoadingMode. Code is
    // resident only after the first launch.
    unsafe { out.write(2) };
    0
}

/// Read the version 1 wrapper declared by the installed fatbinary_section.h.
/// The caller owns the complete input image and referenced payload.
unsafe fn wrapped_image(code: *const u8) -> Result<Vec<u8>> {
    if code.is_null() {
        return Err(INVALID);
    }
    // SAFETY: code points to a valid image, possibly a CUDA wrapper.
    let tag = unsafe { code.cast::<u64>().read_unaligned() };
    if tag != 0x0000_0001_4662_43b1 {
        return Err(UNSUPPORTED);
    }
    // SAFETY: wrapper member data follows the magic and version fields.
    let data = unsafe { code.add(8).cast::<*const u8>().read_unaligned() };
    if data.is_null() {
        return Err(INVALID_IMAGE);
    }
    // SAFETY: a fatbinary starts with a 16-byte container header.
    let header = unsafe { data.cast::<u64>().read_unaligned() };
    if header != 0x0010_0001_ba55_ed50 {
        return Err(UNSUPPORTED);
    }
    let size = unsafe { data.add(8).cast::<u64>().read_unaligned() };
    if size == 0 || size > 1 << 30 {
        return Err(INVALID_IMAGE);
    }
    // SAFETY: the CUDA loader contract requires a complete input through
    // header + declared size. The selected ELF is copied before return.
    let payload = unsafe { std::slice::from_raw_parts(data.add(16), size as usize) };
    cubin::sm75_image(payload).map_err(|_| UNSUPPORTED)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuLibraryLoadData(
    out: *mut *mut c_void,
    code: *const u8,
    _jit: *const i32,
    _jit_values: *const *mut c_void,
    njit: u32,
    options: *const i32,
    _values: *const *mut c_void,
    nopts: u32,
) -> i32 {
    current(|s| {
        if out.is_null() || (nopts != 0 && options.is_null()) {
            return Err(INVALID);
        }
        // CU_LIBRARY_BINARY_IS_PRESERVED is a lifetime hint. Copy either way.
        if njit != 0 || nopts > 1 || (nopts == 1 && unsafe { options.read() } != 1) {
            return Err(UNSUPPORTED);
        }
        // SAFETY: the driver ABI requires code to be a valid image.
        let module = Module::from_image(unsafe { wrapped_image(code) }?)?;
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let library = NEXT.fetch_add(1, Ordering::Relaxed);
        s.modules.insert(id, module);
        s.libraries.insert(library, id);
        // SAFETY: checked writable library handle slot.
        unsafe { out.write(std::ptr::without_provenance_mut(library)) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuLibraryGetModule(out: *mut *mut c_void, library: *mut c_void) -> i32 {
    current(|s| {
        if out.is_null() {
            return Err(INVALID);
        }
        let &id = s.libraries.get(&(library as usize)).ok_or(INVALID_HANDLE)?;
        if !s.modules.contains_key(&id) {
            return Err(INVALID_HANDLE);
        }
        // SAFETY: checked writable module handle slot.
        unsafe { out.write(std::ptr::without_provenance_mut(id)) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cuLibraryUnload(library: *mut c_void) -> i32 {
    current(|s| {
        let id = s
            .libraries
            .remove(&(library as usize))
            .ok_or(INVALID_HANDLE)?;
        s.modules.remove(&id).ok_or(INVALID_HANDLE)?;
        Ok(())
    })
}

// TU117 has four register partitions, 32 resident warps and at most
// 16 blocks per SM. Register allocation is in 256-register warp units.
fn resident_warps(registers: u8) -> Result<u32> {
    let per_warp = (32 * u32::from(registers)).next_multiple_of(256);
    Ok((4 * 16384u32.checked_div(per_warp).ok_or(INVALID_IMAGE)?).min(32))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags(
    out: *mut i32,
    function: *mut c_void,
    block: i32,
    dynamic: usize,
    flags: u32,
) -> i32 {
    current(|session| {
        if out.is_null() || block <= 0 || flags > 1 {
            return Err(INVALID);
        }
        let (image, entry, _) = lookup_function(&mut session.modules, function)?;
        let kernel = cubin::Kernel::parse(image, &entry.name).map_err(|_| UNSUPPORTED)?;
        let limit = entry.dynamic_limit.unwrap_or(49152 - kernel.shared_bytes);
        let count = if dynamic > limit as usize {
            0
        } else {
            let shared = (kernel.shared_bytes + dynamic as u32).next_multiple_of(256);
            let warps = (block as u32).div_ceil(32);
            let blocks = resident_warps(kernel.registers)? / warps;
            blocks
                .min(16)
                .min(65536u32.checked_div(shared).unwrap_or(16))
        };
        // SAFETY: CUDA requires a writable block count slot.
        unsafe { out.write(count as i32) };
        Ok(())
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuOccupancyMaxActiveBlocksPerMultiprocessor(
    out: *mut i32,
    function: *mut c_void,
    block: i32,
    dynamic: usize,
) -> i32 {
    // SAFETY: the caller supplies the same output slot as the flags variant.
    unsafe {
        cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags(out, function, block, dynamic, 0)
    }
}
