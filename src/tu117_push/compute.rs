//! TU117 C5C0 QMD v2.3. Field numbers and initial state are recorded in
//! evidence/cuda/compute.md. Constant banks 0 and 2, one grid.
use super::{COMPUTE, EncodeError, PushBuffer, check_range};

// Both generic pointer windows are outside the context's allocation arena.
pub const SHARED_WINDOW: u64 = 0x7294_0000_0000;
pub const LOCAL_WINDOW: u64 = 0x7293_0000_0000;
pub const LOCAL_PER_TPC: u32 = 0x32_0000;
pub const TPCS: u32 = 8;
pub const LOCAL_BYTES: u32 = LOCAL_PER_TPC * TPCS;
pub const SPAN_BYTES: u32 = 0x20_0000;

#[derive(Clone, Copy)]
pub struct Grid {
    pub blocks: [u32; 3],
    pub threads: [u32; 3],
    pub registers: u8,
    pub shared_bytes: u32,
    pub program: u64,
    pub program_bytes: u32,
    pub constant: u64,
    pub constant_bytes: u32,
    pub constant2: Option<(u64, u32)>,
}

impl Grid {
    pub fn descriptor(&self, fence: u64, payload: u32) -> Result<[u32; 64], EncodeError> {
        let [x, y, z] = self.blocks;
        let [tx, ty, tz] = self.threads;
        if x == 0
            || x > i32::MAX as u32
            || !(1..=65535).contains(&y)
            || !(1..=65535).contains(&z)
            || !(1..=1024).contains(&tx)
            || !(1..=1024).contains(&ty)
            || !(1..=64).contains(&tz)
            || tx * ty * tz > 1024
            || self.shared_bytes > 49152
            || self.registers == 0
            || self.constant_bytes > 65536
        {
            return Err(EncodeError::Length);
        }
        check_range(self.program, self.program_bytes)?;
        check_range(self.constant, self.constant_bytes)?;
        if !self.program.is_multiple_of(256)
            || !self.constant.is_multiple_of(256)
            || !fence.is_multiple_of(4)
        {
            return Err(EncodeError::Alignment);
        }
        if fence == 0 || fence >= 1 << 40 {
            return Err(EncodeError::Address);
        }
        let mut q = [0; 64];
        // Group 63, global caching, release0. Invalidate texture and shader data.
        q[4] = 63 | (1 << 6) | (1 << 10);
        q[5] = 15 << 26;
        q[8] = (self.program >> 8) as u32;
        // L1_SYSMEMBAR, API visible call limit and sampler index.
        q[11] = (1 << 16) | (1 << 26) | (1 << 30);
        q[12..15].copy_from_slice(&self.blocks);
        // Round per-block storage to 256 bytes. Use the larger Turing
        // carveout above the measured 2 KiB threshold for 32-thread blocks.
        let shared = self.shared_bytes.next_multiple_of(256);
        let config = if shared > 2048 { 17 } else { 9 };
        q[17] = shared | (config << 18) | (17 << 25);
        q[18] = 0x23 | (tx << 16);
        q[19] = ty | (tz << 16);
        let registers = u32::from(self.registers).next_multiple_of(8);
        if registers * (tx * ty * tz).next_multiple_of(32) > 65536 {
            return Err(EncodeError::Length);
        }
        q[20] = 1 | (registers << 8) | (config << 17);
        q[23] = fence as u32;
        q[24] = (fence >> 32) as u32 | (1 << 31);
        q[25] = payload;
        q[29] = 1 << 27; // one barrier
        q[30] = 0x640; // measured shader local memory high size
        let prefetch = self.program_bytes.div_ceil(256).min(511);
        q[31] = (0x73 << 24) | (prefetch << 9) | (self.program >> 40) as u32;
        q[32] = self.constant as u32;
        q[33] = (self.constant >> 32) as u32 | (1 << 18) | (self.constant_bytes.div_ceil(16) << 19);
        if let Some((address, size)) = self.constant2 {
            if !(1..=65536).contains(&size) {
                return Err(EncodeError::Length);
            }
            check_range(address, size)?;
            if !address.is_multiple_of(256) {
                return Err(EncodeError::Alignment);
            }
            q[20] |= 1 << 2;
            q[36] = address as u32;
            q[37] = (address >> 32) as u32 | (size.div_ceil(16) << 19);
        }
        q[48] = self.program as u32;
        q[49] = (self.program >> 32) as u32;
        Ok(q)
    }

    pub fn set_parameters(&self, bank: &mut [u8]) -> Result<(), EncodeError> {
        self.set_parameters_with_dynamic(bank, 0)
    }

    /// Bank 0 holds the exact dynamic request, while the QMD describes the
    /// rounded total including static storage.
    pub fn set_parameters_with_dynamic(
        &self,
        bank: &mut [u8],
        dynamic: u32,
    ) -> Result<(), EncodeError> {
        if dynamic > self.shared_bytes
            || bank.len() < 48
            || bank.len() != self.constant_bytes as usize
        {
            return Err(EncodeError::Length);
        }
        for (dst, v) in bank
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(self.threads.into_iter().chain(self.blocks))
        {
            dst.copy_from_slice(&v.to_le_bytes());
        }
        bank[24..32].copy_from_slice(&SHARED_WINDOW.to_le_bytes());
        bank[32..40].copy_from_slice(&LOCAL_WINDOW.to_le_bytes());
        bank[40..44].copy_from_slice(&0xfffdc0u32.to_le_bytes());
        bank[44..48].copy_from_slice(&dynamic.to_le_bytes());
        Ok(())
    }
}

impl PushBuffer {
    pub fn compute_setup(&mut self, local: u64, span: u64) -> Result<(), EncodeError> {
        check_range(local, LOCAL_BYTES)?;
        check_range(span, SPAN_BYTES)?;
        if span + u64::from(SPAN_BYTES) > 1 << 40 {
            return Err(EncodeError::Address);
        }
        if local & 0xffff != 0 || span & 0xffff != 0 {
            return Err(EncodeError::Alignment);
        }
        let split = |v: u64| [(v >> 32) as u32, v as u32];
        self.method(COMPUTE, 0x2a0, &split(SHARED_WINDOW));
        self.method(COMPUTE, 0x310, &[0x703]);
        for i in (0..64).rev() {
            self.method(COMPUTE, 0x248, &[0x20000 | i]);
        }
        self.method(COMPUTE, 0x200, &[(span >> 32) as u32, span as u32, 0x40000]);
        self.method(COMPUTE, 0x790, &split(local));
        self.method(COMPUTE, 0x2e4, &[0, LOCAL_PER_TPC, TPCS]);
        self.method(COMPUTE, 0x7b0, &split(LOCAL_WINDOW));
        Ok(())
    }

    /// C5C0 report semaphore, four-word release after the inline descriptor.
    pub fn report_grid(&mut self, address: u64) -> Result<(), EncodeError> {
        if address == 0 || address >= 1 << 40 {
            return Err(EncodeError::Address);
        }
        if !address.is_multiple_of(16) {
            return Err(EncodeError::Alignment);
        }
        self.method(
            COMPUTE,
            0x1b00,
            &[(address >> 32) as u32, address as u32, 1, 4],
        );
        Ok(())
    }

    pub fn inline_grid(&mut self, address: u64, descriptor: &[u32; 64]) -> Result<(), EncodeError> {
        check_range(address, 256)?;
        if address & 255 != 0 {
            return Err(EncodeError::Alignment);
        }
        self.method(COMPUTE, 0x1698, &[0x1000]);
        self.method(COMPUTE, 0x1698, &[1]);
        let mut inline = [0; 66];
        inline[0] = (address >> 40) as u32;
        inline[1] = (address >> 8) as u32;
        inline[2..].copy_from_slice(descriptor);
        self.method(COMPUTE, 0x318, &inline);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn captured() -> Grid {
        Grid {
            blocks: [3, 1, 1],
            threads: [32, 1, 1],
            registers: 12,
            shared_bytes: 0,
            program: 0x7abd_7f26_6500,
            program_bytes: 9 * 256,
            constant: 0x7abd_7e22_0000,
            constant_bytes: 0x1890,
            constant2: None,
        }
    }
    #[test]
    fn vector_qmd_matches_vendor_fields() {
        let trace = include_str!("../../evidence/cuda/vector-launch.trace");
        let words: Vec<_> = trace
            .split_once("204220c6 ")
            .unwrap()
            .1
            .split_whitespace()
            .map(|x| u32::from_str_radix(x, 16).unwrap())
            .collect();
        let q = captured().descriptor(0x2_04a3_ff7c, 6).unwrap();
        let mut pb = PushBuffer::default();
        pb.inline_grid(0x2_0520_8000, &q).unwrap();
        let packet = &pb.words()[4..];
        assert_eq!(packet[0], 0x204220c6);
        let mut expected = words[..66].to_vec();
        // The fixture never references the vendor's banks 1 and 7.
        expected[22] &= !0x82;
        expected[36..38].fill(0);
        expected[48..50].fill(0);
        assert_eq!(&packet[1..], expected);
    }
    #[test]
    fn constant_bank_two() {
        let mut g = captured();
        g.constant2 = Some((0x745c_9ea3_e500, 16));
        let q = g.descriptor(4, 1).unwrap();
        assert_eq!(q[20] & 0xff, 5);
        assert_eq!(&q[36..38], &[0x9ea3e500, 0x0008745c]);
        g.constant2 = Some((0x100, 65537));
        assert!(g.descriptor(4, 1).is_err());
    }
    #[test]
    fn shared_request_in_reused_bank() {
        let mut g = captured();
        g.shared_bytes = 1536 + 513;
        let mut bank = vec![0xaa; g.constant_bytes as usize];
        g.set_parameters_with_dynamic(&mut bank, 513).unwrap();
        assert_eq!(&bank[40..48], &[0xc0, 0xfd, 0xff, 0, 1, 2, 0, 0]);
        assert_eq!(bank[48], 0xaa);
        assert!(g.set_parameters_with_dynamic(&mut bank, 2050).is_err());
        g.set_parameters(&mut bank).unwrap();
        assert_eq!(&bank[44..48], &[0; 4]);
    }
    #[test]
    fn shared_storage_fields() {
        let mut g = captured();
        for (bytes, word, config) in [
            (128, 0x22240100, 9),
            (257, 0x22240200, 9),
            (1536, 0x22240600, 9),
            (2048, 0x22240800, 9),
            (2049, 0x22440900, 17),
            (49152, 0x2244c000, 17),
        ] {
            g.shared_bytes = bytes;
            let q = g.descriptor(4, 1).unwrap();
            assert_eq!(q[17], word);
            assert_eq!(q[20] >> 17, config);
        }
        g.shared_bytes += 1;
        assert!(g.descriptor(4, 1).is_err());
    }
    #[test]
    fn reject_truncation() {
        let mut g = captured();
        assert!(g.descriptor(1 << 40, 1).is_err());
        g.threads = [1024, 2, 1];
        assert!(g.descriptor(4, 1).is_err());
        g.threads = [1, 1, 1];
        g.blocks[1] = 65536;
        assert!(g.descriptor(4, 1).is_err());
    }
}
