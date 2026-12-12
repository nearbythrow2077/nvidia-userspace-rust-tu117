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
