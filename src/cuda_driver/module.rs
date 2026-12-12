//! Context-owned, single-entry SM75 modules. Keep the image for later launch.
use super::*;
use crate::{cubin, ptx};
use std::ffi::{CStr, OsStr, c_char};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

const INVALID_IMAGE: i32 = 200;
const INVALID_HANDLE: i32 = 400;

pub(super) struct Module {
    image: Vec<u8>,
    name: String,
    function: usize,
    resident: Option<Buffer>,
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
        let name = cubin::single_entry(&image)
            .map_err(|err| match err {
                cubin::Error::Unsupported => UNSUPPORTED,
                _ => INVALID_IMAGE,
            })?
            .to_owned();
        Ok(Self {
            image,
            name,
            function: NEXT.fetch_add(1, Ordering::Relaxed),
            resident: None,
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
        if unsafe { CStr::from_ptr(name) }.to_bytes() != module.name.as_bytes() {
            return Err(500);
        }
        // SAFETY: the output slot receives the same token for repeated lookup.
        unsafe { out.write(std::ptr::without_provenance_mut(module.function)) };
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
        let module = session
            .modules
            .values()
            .find(|m| m.function == function as usize)
            .ok_or(INVALID_HANDLE)?;
        let value = match attr {
            // CU_FUNC_ATTRIBUTE_NUM_REGS and CU_FUNC_ATTRIBUTE_BINARY_VERSION.
            4 => {
                cubin::Kernel::parse(&module.image, &module.name)
                    .map_err(|_| INVALID_IMAGE)?
                    .registers as i32
            }
            6 => i32::from(module.image[48]), // SM version in validated ELF e_flags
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
    use crate::tu117_push::compute::{Grid, LOCAL_BYTES, SPAN_BYTES};
    current(|session| {
        if shared != 0 || !stream.is_null() || !extra.is_null() {
            return Err(UNSUPPORTED);
        }
        if params.is_null() {
            return Err(INVALID);
        }
        let module = session
            .modules
            .values_mut()
            .find(|m| m.function == function as usize)
            .ok_or(INVALID_HANDLE)?;
        let kernel =
            cubin::Kernel::parse(&module.image, &module.name).map_err(|_| INVALID_IMAGE)?;
        if kernel
            .argument_ranges()
            .first()
            .is_none_or(|range| range.start < 0x160)
        {
            return Err(UNSUPPORTED);
        }
        let mut values = Vec::new();
        for (index, range) in kernel.argument_ranges().iter().enumerate() {
            // SAFETY: the launch ABI requires one readable pointer per parameter
            // and the corresponding scalar storage described by the cubin.
            let ptr = unsafe { params.add(index).read() };
            if ptr.is_null() {
                return Err(INVALID);
            }
            values.push(unsafe { std::slice::from_raw_parts(ptr, range.len()) });
        }
        let mut bank = kernel.constant0(&values).map_err(|_| INVALID)?;
        let code_bytes = u32::try_from(kernel.text.len()).map_err(|_| INVALID_IMAGE)?;
        let constant_bytes = u32::try_from(bank.len()).map_err(|_| INVALID_IMAGE)?;
        if constant_bytes > 65536 {
            return Err(UNSUPPORTED);
        }
        // Keep 4 KiB of additional mapped storage past the last instruction.
        // Bank zero has its own 64 KiB range before the program.
        const CODE: usize = 65536;
        if module.resident.is_none() {
            let mut buffer = session
                .context
                .allocate_shared(MemoryKind::Device, CODE + kernel.text.len() + 4096)
                .map_err(error)?;
            buffer.write(CODE, kernel.text).map_err(error)?;
            module.resident = Some(buffer);
        }
        let buffer = module.resident.as_mut().ok_or(INVALID_HANDLE)?;
        let grid = Grid {
            blocks: [gx, gy, gz],
            threads: [bx, by, bz],
            registers: kernel.registers,
            program: buffer.gpu_address() + CODE as u64,
            program_bytes: code_bytes,
            constant: buffer.gpu_address(),
            constant_bytes,
        };
        grid.set_parameters(&mut bank).map_err(|_| INVALID)?;
        buffer.write(0, &bank).map_err(error)?;
        if session.scratch.is_none() {
            session.scratch = Some(
                session
                    .context
                    .allocate_shared(
                        MemoryKind::Device,
                        (SPAN_BYTES + LOCAL_BYTES + 256) as usize,
                    )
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
