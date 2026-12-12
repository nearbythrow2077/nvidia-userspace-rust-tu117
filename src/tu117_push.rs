//! Offline Turing GPFIFO and copy method encoding. No queue writes.
//! Field sources and scope are in evidence/cuda/push.md.
pub mod compute;

const COMPUTE: u32 = 1;
const COPY: u32 = 4;
const SET_OBJECT: u32 = 0;
const SET_SEMAPHORE_A: u32 = 0x240;
const LAUNCH_DMA: u32 = 0x300;
const OFFSET_IN_UPPER: u32 = 0x400;
const OFFSET_OUT_UPPER: u32 = 0x408;
const LINE_LENGTH_IN: u32 = 0x418;
const SET_REMAP_CONST_B: u32 = 0x704;
const SYSTEM_FLUSH: u32 = 1 << 2;
const NON_PIPELINED_PITCH: u32 = 2 | (1 << 7) | (1 << 8);
const REMAP: u32 = 1 << 10;
const RELEASE_ONE_WORD: u32 = 1 << 3;
const MAX_WORDS: usize = (1 << 21) - 1;

#[derive(Debug, PartialEq, Eq)]
pub enum EncodeError {
    Address,
    Alignment,
    Length,
    Overlap,
}

/// An incrementing-method stream. All addresses are GPU virtual addresses.
/// Field checks here do not establish mapping ownership or channel readiness.
#[derive(Default)]
pub struct PushBuffer(Vec<u32>);

fn check_range(base: u64, bytes: u32) -> Result<(), EncodeError> {
    if bytes == 0 {
        return Err(EncodeError::Length);
    }
    if base == 0 || base > (1 << 49) - u64::from(bytes) {
        return Err(EncodeError::Address);
    }
    Ok(())
}

impl PushBuffer {
    pub fn words(&self) -> &[u32] {
        &self.0
    }

    fn method(&mut self, subchannel: u32, offset: u32, data: &[u32]) {
        debug_assert!(subchannel < 8 && offset.is_multiple_of(4));
        debug_assert!(!data.is_empty() && offset as usize / 4 + data.len() <= 4096);
        self.0
            .push((1 << 29) | ((data.len() as u32) << 16) | (subchannel << 13) | (offset >> 2));
        self.0.extend_from_slice(data);
    }

    pub fn bind_compute(&mut self) {
        self.method(COMPUTE, SET_OBJECT, &[0xc5c0]);
    }

    pub fn bind_copy(&mut self) {
        self.method(COPY, SET_OBJECT, &[0xc5b5]);
    }

    pub fn copy(&mut self, dst: u64, src: u64, bytes: u32) -> Result<(), EncodeError> {
        check_range(dst, bytes)?;
        check_range(src, bytes)?;
        if dst.abs_diff(src) < u64::from(bytes) {
            return Err(EncodeError::Overlap);
        }
        self.method(
            COPY,
            OFFSET_IN_UPPER,
            &[
                (src >> 32) as u32,
                src as u32,
                (dst >> 32) as u32,
                dst as u32,
            ],
        );
        self.method(COPY, LINE_LENGTH_IN, &[bytes]);
        self.method(COPY, LAUNCH_DMA, &[NON_PIPELINED_PITCH | SYSTEM_FLUSH]);
        Ok(())
    }

    pub fn memset8(&mut self, dst: u64, value: u8, bytes: u32) -> Result<(), EncodeError> {
        check_range(dst, bytes)?;
        // Select CONST_B for X, one one-byte component.
        self.method(COPY, SET_REMAP_CONST_B, &[u32::from(value), 5]);
        self.method(COPY, OFFSET_OUT_UPPER, &[(dst >> 32) as u32, dst as u32]);
        self.method(COPY, LINE_LENGTH_IN, &[bytes]);
        self.method(
            COPY,
            LAUNCH_DMA,
            &[NON_PIPELINED_PITCH | SYSTEM_FLUSH | REMAP],
        );
        Ok(())
    }

    pub fn release(&mut self, address: u64, payload: u32) -> Result<(), EncodeError> {
        check_range(address, 4)?;
        if !address.is_multiple_of(4) {
            return Err(EncodeError::Alignment);
        }
        self.method(
            COPY,
            SET_SEMAPHORE_A,
            &[(address >> 32) as u32, address as u32, payload],
        );
        self.method(COPY, LAUNCH_DMA, &[SYSTEM_FLUSH | RELEASE_ONE_WORD]);
        Ok(())
    }

    /// C46F main-level, unconditional fetch, SYNC_PROCEED. The GP entry has
    /// narrower address fields than the CE methods. Length is in dwords.
    pub fn gpfifo_entry(&self, base: u64) -> Result<u64, EncodeError> {
        let words = self.0.len();
        if words == 0 || words > MAX_WORDS {
            return Err(EncodeError::Length);
        }
        if !base.is_multiple_of(4) {
            return Err(EncodeError::Alignment);
        }
        if base == 0 || base > (1 << 40) - 4 * words as u64 {
            return Err(EncodeError::Address);
        }
        Ok(base | ((words as u64) << 42))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_bindings_and_entry() {
        let mut pb = PushBuffer::default();
        assert_eq!(pb.gpfifo_entry(4096), Err(EncodeError::Length));
        pb.bind_compute();
        pb.bind_copy();
        assert_eq!(pb.words(), [0x20012000, 0xc5c0, 0x20018000, 0xc5b5]);
        assert_eq!(pb.gpfifo_entry(0x2_04a00000), Ok(0x1002_04a00000));
        assert_eq!(pb.gpfifo_entry((1 << 40) - 12), Err(EncodeError::Address));
        assert_eq!(pb.gpfifo_entry(4097), Err(EncodeError::Alignment));
    }

    #[test]
    fn copy_fill_and_fence() {
        let mut pb = PushBuffer::default();
        pb.copy(0x2_00000001, 0x1_00000002, 17).unwrap();
        pb.memset8(0x3_00000040, 0xfa, 3).unwrap();
        pb.release(0x4_00000010, 43).unwrap();
        assert_eq!(
            pb.words(),
            [
                0x20048100, 1, 2, 2, 1, 0x20018106, 17, 0x200180c0, 0x186, 0x200281c1, 0xfa, 5,
                0x20028102, 3, 64, 0x20018106, 3, 0x200180c0, 0x586, 0x20038090, 4, 16, 43,
                0x200180c0, 0xc,
            ]
        );
    }

    #[test]
    fn errors_leave_stream_untouched() {
        let mut pb = PushBuffer::default();
        assert_eq!(pb.copy(100, 101, 2), Err(EncodeError::Overlap));
        assert_eq!(pb.memset8((1 << 49) - 1, 1, 2), Err(EncodeError::Address));
        assert_eq!(pb.copy(1, u64::MAX, 1), Err(EncodeError::Address));
        assert_eq!(pb.release(3, 0), Err(EncodeError::Alignment));
        assert_eq!(pb.memset8(1, 0, 0), Err(EncodeError::Length));
        assert!(pb.words().is_empty());
    }
}
