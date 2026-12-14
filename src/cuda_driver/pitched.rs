//! Linux CUDA_MEMCPY2D_v2 layout. Only linear device memory is supported.
use super::*;

#[repr(C)]
struct Plane {
    x: usize,
    y: usize,
    kind: u32,
    host: *mut c_void,
    device: u64,
    array: *mut c_void,
    pitch: usize,
}

#[repr(C)]
pub struct Copy2d {
    src: Plane,
    dst: Plane,
    width: usize,
    height: usize,
}

impl Plane {
    fn range(
        &self,
        session: &Session,
        width: usize,
        height: usize,
    ) -> Result<std::ops::Range<u64>> {
        if self.kind != 2 && self.kind != 4 {
            return Err(UNSUPPORTED);
        }
        if self.x.checked_add(width).ok_or(INVALID)? > self.pitch {
            return Err(INVALID);
        }
        let offset = self
            .y
            .checked_mul(self.pitch)
            .and_then(|v| v.checked_add(self.x))
            .ok_or(INVALID)?;
        let length = (height - 1)
            .checked_mul(self.pitch)
            .and_then(|v| v.checked_add(width))
            .ok_or(INVALID)?;
        let start = self.device.checked_add(offset as u64).ok_or(INVALID)?;
        let (buffer, at) = session.locate(start)?;
        if at.checked_add(length).ok_or(INVALID)? > buffer.borrow().len_bytes() {
            return Err(INVALID);
        }
        Ok(start..start.checked_add(length as u64).ok_or(INVALID)?)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cuMemcpy2DAsync_v2(copy: *const Copy2d, stream: *mut c_void) -> i32 {
    current(|s| {
        s.streams.validate(stream)?;
        // SAFETY: CUDA supplies a readable CUDA_MEMCPY2D_v2 for this call.
        let c = unsafe { copy.as_ref() }.ok_or(INVALID)?;
        if c.width == 0 || c.height == 0 {
            return Ok(());
        }
        let src = c.src.range(s, c.width, c.height)?;
        let dst = c.dst.range(s, c.width, c.height)?;
        if src.start < dst.end && dst.start < src.end {
            return Err(UNSUPPORTED);
        }
        let width = u32::try_from(c.width).map_err(|_| INVALID)?;
        let mut queue = s.queue.borrow_mut();
        for start in (0..c.height).step_by(64) {
            let end = (start + 64).min(c.height);
            let rows = (start..end).map(|i| {
                (
                    dst.start + (i * c.dst.pitch) as u64,
                    src.start + (i * c.src.pitch) as u64,
                )
            });
            // SAFETY: range() checked both rectangles against live mappings
            // under this session lock. They are disjoint and remain pinned.
            unsafe { queue.copy_rows(rows, width) }.map_err(error)?;
        }
        Ok(())
    })
}
