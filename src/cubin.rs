//! Bounded ELF64 reader for SM70/SM75 ptxas kernels with scalar parameters.
//! Handles paired SM75 UMOV relocations into initialized global storage.

use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidElf,
    Unsupported,
    MissingSection,
    Metadata,
    Arguments,
}

type Result<T> = std::result::Result<T, Error>;

fn field<const N: usize>(data: &[u8], at: usize) -> Result<[u8; N]> {
    data.get(at..)
        .and_then(|rest| rest.first_chunk())
        .copied()
        .ok_or(Error::InvalidElf)
}

fn half(data: &[u8], at: usize) -> Result<usize> {
    Ok(u16::from_le_bytes(field(data, at)?) as usize)
}

fn word(data: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(field(data, at)?))
}

fn offset(data: &[u8], at: usize) -> Result<usize> {
    u64::from_le_bytes(field(data, at)?)
        .try_into()
        .map_err(|_| Error::InvalidElf)
}

fn region(data: &[u8], start: usize, size: usize) -> Result<&[u8]> {
    data.get(start..)
        .and_then(|s| s.get(..size))
        .ok_or(Error::InvalidElf)
}

fn contents<'a>(data: &'a [u8], header: &[u8]) -> Result<&'a [u8]> {
    region(data, offset(header, 24)?, offset(header, 32)?)
}

struct Elf<'a> {
    data: &'a [u8],
    sections: &'a [u8],
    names: &'a [u8],
}

impl<'a> Elf<'a> {
    fn parse(data: &'a [u8]) -> Result<Self> {
        if data.get(..8) != Some(b"\x7fELF\x02\x01\x01\x33")
            || !matches!(half(data, 16)?, 1 | 2)
            || half(data, 18)? != 190
            || half(data, 52)? != 64
            || half(data, 58)? != 64
        {
            return Err(Error::InvalidElf);
        }
        if !matches!(word(data, 48)? & 0xff, 70 | 75) {
            return Err(Error::Unsupported);
        }
        let sections = region(data, offset(data, 40)?, half(data, 60)? * 64)?;
        let strings = region(sections, half(data, 62)? * 64, 64)?;
        if word(strings, 4)? != 3 {
            return Err(Error::InvalidElf);
        }
        Ok(Self {
            data,
            sections,
            names: contents(data, strings)?,
        })
    }

    /// cuBLAS ET_REL emits a zero-filled .nv.shared and one R_CUDA_32
    /// marker on its last word. The storage is per CTA, never a GPU pointer.
    fn shared_marker(&self, entry: &str, text_index: usize) -> Result<u32> {
        let (index, target, data) = self.section(&format!(".nv.shared.{entry}"), 1)?;
        let (symtab, _, symbols) = self.section(".symtab", 2)?;
        let (_, _, strings) = self.section(".strtab", 3)?;
        let (section, shared, rel) = self.section(&format!(".rela.nv.shared.{entry}"), 4)?;
        let header = region(self.sections, section * 64, 64)?;
        if target as usize != text_index
            || shared as usize != index
            || !(4..=49152).contains(&data.len())
            || !data.len().is_multiple_of(4)
            || data.iter().any(|&v| v != 0)
            || word(header, 40)? as usize != symtab
            || offset(header, 56)? != 24
            || rel.len() != 24
            || offset(rel, 0)? != data.len() - 4
            || word(rel, 8)? != 1
            || offset(rel, 16)? != 0
        {
            return Err(Error::Unsupported);
        }
        let symbol = region(
            symbols,
            (word(rel, 12)? as usize)
                .checked_mul(24)
                .ok_or(Error::Metadata)?,
            24,
        )?;
        let name = strings
            .get(word(symbol, 0)? as usize..)
            .ok_or(Error::InvalidElf)?;
        if symbol[4] != 0x10
            || half(symbol, 6)? != 0
            || !name.starts_with(format!("shmem_reloc_{entry}\0").as_bytes())
        {
            return Err(Error::Unsupported);
        }
        for (i, h) in self.sections.as_chunks::<64>().0.iter().enumerate() {
            if matches!(word(h, 4)?, 4 | 9) && i != section && word(h, 44)? as usize == index {
                return Err(Error::Unsupported);
            }
        }
        Ok(data.len() as u32)
    }

    fn global_relocations(&self, rel: &[u8], text: &[u8]) -> Result<Globals<'a>> {
        let (index, data) = initialized_globals(self)?;
        let (_, _, symbols) = self.section(".symtab", 2)?;
        let records = contents(self.data, rel)?;
        if records.is_empty()
            || !records.len().is_multiple_of(16)
            || offset(rel, 56)? != 16
            || !symbols.len().is_multiple_of(24)
        {
            return Err(Error::Metadata);
        }
        let mut patches = std::collections::BTreeMap::new();
        let mut pairs = std::collections::BTreeMap::<usize, [usize; 2]>::new();
        for record in records.as_chunks::<16>().0 {
            let at = offset(record, 0)?;
            let kind = match word(record, 8)? {
                0x38 => 0, // R_CUDA_ABS32_LO_32
                0x39 => 1, // R_CUDA_ABS32_HI_32
                _ => return Err(Error::Unsupported),
            };
            let sym = word(record, 12)? as usize;
            let symbol = region(symbols, sym.checked_mul(24).ok_or(Error::Metadata)?, 24)?;
            let start = offset(symbol, 8)?;
            let len = offset(symbol, 16)?;
            if symbol[4] != 1 || half(symbol, 6)? != index || len == 0 {
                return Err(Error::Unsupported);
            }
            region(data, start, len)?;
            let inst = region(text, at, 16)?;
            // Only the zero-immediate, unpredicated UMOV encoding observed on SM75.
            if !at.is_multiple_of(16)
                || half(inst, 0)? != 0x7882
                || word(inst, 4)? != 0
                || patches.insert(at + 4, (start, kind)).is_some()
            {
                return Err(Error::Unsupported);
            }
            pairs.entry(sym).or_default()[kind] += 1;
        }
        if pairs.values().any(|p| p[0] != p[1]) {
            return Err(Error::Metadata);
        }
        Ok(Globals { data, patches })
    }

    fn section(&self, name: &str, kind: u32) -> Result<(usize, u32, &'a [u8])> {
        let mut found = None;
        for (index, header) in self.sections.as_chunks::<64>().0.iter().enumerate() {
            let tail = self
                .names
                .get(word(header, 0)? as usize..)
                .ok_or(Error::InvalidElf)?;
            if tail.starts_with(name.as_bytes()) && tail.get(name.len()) == Some(&0) {
                if found.is_some() || word(header, 4)? != kind {
                    return Err(Error::InvalidElf);
                }
                found = Some((index, word(header, 44)?, contents(self.data, header)?));
            }
        }
        found.ok_or(Error::MissingSection)
    }
}

fn initialized_globals<'a>(elf: &Elf<'a>) -> Result<(usize, &'a [u8])> {
    let (index, _, data) = elf.section(".nv.global.init", 1)?;
    if data.is_empty() {
        return Err(Error::Metadata);
    }
    for h in elf.sections.as_chunks::<64>().0 {
        if matches!(word(h, 4)?, 4 | 9) && word(h, 44)? as usize == index {
            return Err(Error::Unsupported);
        }
    }
    Ok((index, data))
}

/// Find an initialized object and return the whole backing section and its subrange.
pub fn global<'a>(image: &'a [u8], name: &[u8]) -> Result<(&'a [u8], Range<usize>)> {
    let elf = Elf::parse(image)?;
    let (index, data) = initialized_globals(&elf)?;
    let (_, _, symbols) = elf.section(".symtab", 2)?;
    let (_, _, strings) = elf.section(".strtab", 3)?;
    if !symbols.len().is_multiple_of(24) {
        return Err(Error::Metadata);
    }
    for symbol in symbols.as_chunks::<24>().0 {
        if symbol[4] & 15 != 1 || half(symbol, 6)? != index {
            continue;
        }
        let tail = strings
            .get(word(symbol, 0)? as usize..)
            .ok_or(Error::InvalidElf)?;
        if tail.starts_with(name) && tail.get(name.len()) == Some(&0) {
            let start = offset(symbol, 8)?;
            let len = offset(symbol, 16)?;
            region(data, start, len)?;
            return Ok((data, start..start + len));
        }
    }
    Err(Error::MissingSection)
}

/// Index the text sections of a compatible image. Kernel dependencies and
/// parameter records are validated separately for each selected entry.
pub fn entries(data: &[u8]) -> Result<Vec<&str>> {
    let elf = Elf::parse(data)?;
    let mut names = Vec::new();
    for h in elf.sections.as_chunks::<64>().0 {
        let tail = elf
            .names
            .get(word(h, 0)? as usize..)
            .ok_or(Error::InvalidElf)?;
        let name = std::ffi::CStr::from_bytes_until_nul(tail).map_err(|_| Error::InvalidElf)?;
        if let Some(name) = name.to_bytes().strip_prefix(b".text.") {
            if name.is_empty() || word(h, 4)? != 1 || contents(data, h)?.is_empty() {
                return Err(Error::InvalidElf);
            }
            names.push(std::str::from_utf8(name).map_err(|_| Error::Unsupported)?);
        }
    }
    if names.is_empty() {
        // CUDA libraries can supply a data-only module.
        initialized_globals(&elf)?;
    }
    names.sort_unstable();
    if names.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(Error::InvalidElf);
    }
    Ok(names)
}

/// Preserve the original single-kernel probe's validation contract.
pub fn single_entry(data: &[u8]) -> Result<&str> {
    let names = entries(data)?;
    if names.len() != 1 {
        return Err(Error::Unsupported);
    }
    Kernel::parse(data, names[0])?;
    Ok(names[0])
}

#[derive(Debug)]
pub struct Globals<'a> {
    pub data: &'a [u8],
    patches: std::collections::BTreeMap<usize, (usize, usize)>,
}

impl Globals<'_> {
    pub fn relocate(&self, text: &mut [u8], base: u64) -> Result<()> {
        for (&at, &(start, kind)) in &self.patches {
            let address = base.checked_add(start as u64).ok_or(Error::Metadata)?;
            let value = (address >> (kind * 32)) as u32;
            text.get_mut(at..at + 4)
                .ok_or(Error::Metadata)?
                .copy_from_slice(&value.to_le_bytes());
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct Kernel<'a> {
    pub text: &'a [u8],
    pub registers: u8,
    pub shared_bytes: u32,
    pub constant2: &'a [u8],
    pub max_threads: Option<u32>,
    pub globals: Option<Globals<'a>>,
    bank: &'a [u8],
    arguments: Vec<Range<usize>>,
}

impl<'a> Kernel<'a> {
    /// Parse the entry's code and constant-bank parameter layout.
    pub fn parse(data: &'a [u8], entry: &str) -> Result<Self> {
        let elf = Elf::parse(data)?;
        let (index, flags, text) = elf.section(&format!(".text.{entry}"), 1)?;
        let (_, bank_target, bank) = elf.section(&format!(".nv.constant0.{entry}"), 1)?;
        let (_, info_target, info) = elf.section(&format!(".nv.info.{entry}"), 0x70000000)?;
        if text.is_empty()
            || !text.len().is_multiple_of(16)
            || index != bank_target as usize
            || index != info_target as usize
        {
            return Err(Error::InvalidElf);
        }
        let mut shared = if half(data, 16)? == 1 {
            Some(elf.shared_marker(entry, index)?)
        } else {
            None
        };
        let mut globals = None;
        for h in elf.sections.as_chunks::<64>().0 {
            if word(h, 44)? as usize != index {
                continue;
            }
            match word(h, 4)? {
                9 if globals.is_none() && half(data, 16)? == 2 => {
                    globals = Some(elf.global_relocations(h, text)?)
                }
                4 | 9 => return Err(Error::Unsupported),
                8 => {
                    // SHT_NOBITS has no file-backed contents.
                    let name = elf
                        .names
                        .get(word(h, 0)? as usize..)
                        .ok_or(Error::InvalidElf)?;
                    if shared.is_some()
                        || !name.starts_with(format!(".nv.shared.{entry}\0").as_bytes())
                    {
                        return Err(Error::Unsupported);
                    }
                    let size = offset(h, 32)?;
                    if size > 49152 {
                        return Err(Error::Unsupported);
                    }
                    shared = Some(size as u32);
                }
                _ => (),
            }
        }
        let constant2 = match elf.section(&format!(".nv.constant2.{entry}"), 1) {
            Ok((section, target, bytes))
                if target as usize == index && (1..=65536).contains(&bytes.len()) =>
            {
                for h in elf.sections.as_chunks::<64>().0 {
                    if matches!(word(h, 4)?, 4 | 9) && word(h, 44)? as usize == section {
                        return Err(Error::Unsupported);
                    }
                }
                bytes
            }
            Err(Error::MissingSection) => &[][..],
            _ => return Err(Error::Unsupported),
        };
        if bank.len() > 65536 {
            return Err(Error::Unsupported);
        }
        let (arguments, max_threads) = layout(info, bank.len())?;
        Ok(Self {
            text,
            registers: (flags >> 24) as u8,
            shared_bytes: shared.unwrap_or_default(),
            constant2,
            max_threads,
            globals,
            bank,
            arguments,
        })
    }

    /// Consume metadata once when a module entry becomes resident.
    #[cfg(all(feature = "driver-abi", not(feature = "vendor-interop")))]
    pub(crate) fn into_parameters(self) -> (Vec<u8>, Vec<Range<usize>>) {
        (self.bank.to_vec(), self.arguments)
    }

    pub fn argument_ranges(&self) -> &[Range<usize>] {
        &self.arguments
    }

    /// Overlay little-endian argument bytes, preserving the bank template.
    /// Launch-specific reserved fields still need to be initialized separately.
    pub fn constant0(&self, values: &[&[u8]]) -> Result<Vec<u8>> {
        if values.len() != self.arguments.len() {
            return Err(Error::Arguments);
        }
        let mut bank = self.bank.to_vec();
        for (range, value) in self.arguments.iter().zip(values) {
            if value.len() != range.len() {
                return Err(Error::Arguments);
            }
            bank[range.clone()].copy_from_slice(value);
        }
        Ok(bank)
    }
}

fn layout(mut info: &[u8], bank_size: usize) -> Result<(Vec<Range<usize>>, Option<u32>)> {
    let mut max_threads = None;
    let mut window = None;
    let mut size = None;
    let mut fields = Vec::new();
    while !info.is_empty() {
        let [format, attr] = field(info, 0)?;
        let value = half(info, 2)?;
        let len = match format {
            1..=3 => 0,
            4 => value,
            _ => return Err(Error::Unsupported),
        };
        let payload = region(info, 4, len)?;
        info = &info[4 + len..];
        match (format, attr) {
            (4, 0x05) if len == 12 && max_threads.is_none() => {
                // EIATTR_MAX_THREADS from nvcc __launch_bounds__.
                let threads = word(payload, 0)?;
                if !(1..=1024).contains(&threads)
                    || word(payload, 4)? != 1
                    || word(payload, 8)? != 1
                {
                    return Err(Error::Unsupported);
                }
                max_threads = Some(threads);
            }
            (4, 0x0a) if len == 8 && window.is_none() => {
                window = Some((half(payload, 4)?, half(payload, 6)?));
            }
            (3, 0x19) if size.is_none() => size = Some(value),
            (4, 0x17) if len == 12 => {
                // SM75 EIATTR_KPARAM_INFO encodes the byte width above
                // bit 17, including aggregate arguments such as uint3.
                let format = word(payload, 8)?;
                let width = (format >> 18) as usize;
                if format & 0x3ffff != 0x1f000 || width == 0 {
                    return Err(Error::Unsupported);
                }
                fields.push((half(payload, 4)?, half(payload, 6)?, width));
            }
            (_, 0x05 | 0x0a | 0x19 | 0x17) => return Err(Error::Metadata),
            _ => (),
        }
    }
    let (base, length) = window.ok_or(Error::Metadata)?;
    if size != Some(length) || base + length > bank_size || fields.is_empty() {
        return Err(Error::Metadata);
    }
    fields.sort_unstable();
    let mut ranges = Vec::new();
    let mut end = 0;
    for (ordinal, start, width) in fields {
        if ordinal != ranges.len() || start < end || start + width > length {
            return Err(Error::Metadata);
        }
        end = start + width;
        ranges.push(base + start..base + end);
    }
    Ok((ranges, max_threads))
}

/// Decode one raw LZ4 block using only previously produced bytes as history.
fn unpack(input: &[u8], expected: usize) -> Result<Vec<u8>> {
    fn length(input: &mut &[u8], nibble: u8) -> Result<usize> {
        let mut n = usize::from(nibble);
        if n == 15 {
            loop {
                let extra = input.split_off_first().ok_or(Error::InvalidElf)?;
                n = n
                    .checked_add(usize::from(*extra))
                    .ok_or(Error::InvalidElf)?;
                if *extra != 255 {
                    break;
                }
            }
        }
        Ok(n)
    }
    if expected == 0 || expected > 256 * 1024 * 1024 {
        return Err(Error::Unsupported);
    }
    let mut out = Vec::new();
    let mut rest = input;
    while let Some(&token) = rest.split_off_first() {
        let n = length(&mut rest, token >> 4)?;
        if n > expected - out.len() {
            return Err(Error::InvalidElf);
        }
        out.extend_from_slice(rest.split_off(..n).ok_or(Error::InvalidElf)?);
        if rest.is_empty() {
            break;
        }
        let distance = half(rest, 0)?;
        rest = &rest[2..];
        let count = length(&mut rest, token & 15)? + 4;
        if distance == 0 || distance > out.len() || count > expected - out.len() {
            return Err(Error::InvalidElf);
        }
        for _ in 0..count {
            out.push(out[out.len() - distance]);
        }
    }
    if out.len() != expected {
        return Err(Error::InvalidElf);
    }
    Ok(out)
}

/// Prefer native SM75 code, then the compatible SM70 record in CUDA 12 cuBLAS.
pub fn sm75_image(mut records: &[u8]) -> Result<Vec<u8>> {
    let mut fallback = None;
    while !records.is_empty() {
        let kind = half(records, 0)?;
        let header = word(records, 4)? as usize;
        let padded = offset(records, 8)?;
        if header < 32 || !header.is_multiple_of(8) || !padded.is_multiple_of(8) {
            return Err(Error::InvalidElf);
        }
        let body = region(records, header, padded)?;
        let target = word(records, 28)?;
        if kind == 2 && matches!(target, 70 | 75) {
            let record = (&records[..header], body);
            if target == 75 {
                return decode_record(record);
            }
            fallback.get_or_insert(record);
        }
        records = &records[header + padded..];
    }
    decode_record(fallback.ok_or(Error::Unsupported)?)
}

fn decode_record((header, body): (&[u8], &[u8])) -> Result<Vec<u8>> {
    let image = if header.len() >= 64 && word(header, 40)? & 0x2000 != 0 {
        let stored = word(header, 16)? as usize;
        let expanded = offset(header, 56)?;
        unpack(region(body, 0, stored)?, expanded)?
    } else {
        body.to_vec()
    };
    if !image.starts_with(b"\x7fELF") || word(&image, 48)? & 0xff != word(header, 28)? {
        return Err(Error::InvalidElf);
    }
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_global_address_fields() {
        let globals = Globals {
            data: &[0; 32],
            patches: [(4, (16, 0)), (20, (16, 1))].into(),
        };
        let mut text = [0xa5; 32];
        globals.relocate(&mut text, 0x1234_ffff_fff0).unwrap();
        assert_eq!(word(&text, 4), Ok(0));
        assert_eq!(word(&text, 20), Ok(0x1235));
        assert_eq!(word(&text, 0), Ok(0xa5a5a5a5));
        assert!(globals.relocate(&mut text[..23], 0).is_err());
        assert!(globals.relocate(&mut text, u64::MAX).is_err());
    }

    #[test]
    fn compressed_history() {
        let example = [0x22, b'a', b'b', 2, 0, 0x50, 1, 2, 3, 4, 5];
        assert_eq!(
            unpack(&example, 13).unwrap(),
            b"abababab\x01\x02\x03\x04\x05"
        );
        for n in 0..example.len() {
            assert!(unpack(&example[..n], 13).is_err());
        }
        assert!(unpack(&[0, 0, 0], 4).is_err());
        assert!(unpack(&[0, 1, 0], 4).is_err());
        assert!(unpack(&example, 7).is_err());
        assert!(unpack(&[0xf0, 255], 4096).is_err());
    }

    #[test]
    #[ignore = "requires the installed CUDA 12.0 ptxas"]
    fn compressed_data_only_module() {
        let image = crate::ptx::assemble_sm75(
            std::path::Path::new("/usr/bin/ptxas"),
            ".version 7.5\n.target sm_75\n.address_size 64\n.visible .global .align 4 .u32 bias[4] = {11,7,13,23};\n",
            3,
        ).unwrap();
        // A single long literal run exercises the raw block length extension.
        let mut record = vec![0; 64];
        record[0] = 2;
        record[4] = 64;
        record[28] = 75;
        record[41] = 0x20;
        record[56..64].copy_from_slice(&(image.len() as u64).to_le_bytes());
        record.push(0xf0);
        let extra = image.len() - 15;
        record.extend(std::iter::repeat_n(255, extra / 255));
        record.push((extra % 255) as u8);
        record.extend_from_slice(&image);
        let stored = record.len() - 64;
        let padded = stored.next_multiple_of(8);
        record[16..20].copy_from_slice(&(stored as u32).to_le_bytes());
        record[8..16].copy_from_slice(&(padded as u64).to_le_bytes());
        record.resize(64 + padded, 0);
        let decoded = sm75_image(&record).unwrap();
        assert_eq!(decoded, image);
        assert!(entries(&decoded).unwrap().is_empty());
        assert_eq!(global(&decoded, b"bia"), Err(Error::MissingSection));
        let (data, range) = global(&decoded, b"bias").unwrap();
        assert_eq!(
            &data[range],
            [11u32, 7, 13, 23].map(u32::to_le_bytes).concat()
        );
        record[16..20].fill(0xff);
        assert!(sm75_image(&record).is_err());
    }

    #[test]
    fn fatbin_records() {
        let mut data = [0u8; 176];
        for (i, arch) in [(0, 70), (88, 75)] {
            data[i] = 2;
            data[i + 4] = 32;
            data[i + 8] = 56;
            data[i + 28] = arch;
            data[i + 32..i + 36].copy_from_slice(b"\x7fELF");
            data[i + 80] = arch;
        }
        assert_eq!(sm75_image(&data), Ok(data[120..].to_vec()));
        assert_eq!(sm75_image(&data[..88]), Ok(data[32..88].to_vec()));
        for i in (0..88).chain(89..data.len()) {
            assert!(sm75_image(&data[..i]).is_err());
        }
        data[168] = 80;
        assert!(sm75_image(&data).is_err());
        data[88 + 4] = 0;
        assert!(sm75_image(&data).is_err());
    }

    #[test]
    fn bounded_regions_reject_wraparound() {
        assert_eq!(region(&[0; 4], 1, usize::MAX), Err(Error::InvalidElf));
        assert_eq!(region(&[], usize::MAX, 1), Err(Error::InvalidElf));
        assert!(layout(&[4, 0x17, 12, 0], 1024).is_err());
    }

    #[test]
    #[ignore = "requires the installed CUDA 12.0 ptxas"]
    fn vector_add() {
        let data = crate::ptx::assemble_sm75(
            std::path::Path::new("/usr/bin/ptxas"),
            include_str!("../validation/cuda/vector_add.ptx"),
            3,
        )
        .unwrap();
        assert_eq!(single_entry(&data), Ok("vector_add"));
        let kernel = Kernel::parse(&data, "vector_add").unwrap();
        assert_eq!((kernel.text.len(), kernel.registers), (256, 12));
        assert_eq!(
            kernel.argument_ranges(),
            [352..360, 360..368, 368..376, 376..380]
        );
        let bank = kernel
            .constant0(&[&[1; 8], &[2; 8], &[3; 8], &[4; 4]])
            .unwrap();
        assert_eq!(&bank[..352], &[0; 352]);
        assert_eq!(
            &bank[352..],
            [[1; 8].as_slice(), &[2; 8], &[3; 8], &[4; 4]].concat()
        );
        assert_eq!(kernel.constant0(&[]), Err(Error::Arguments));
        assert_eq!(
            kernel.constant0(&[[0; 4].as_slice(); 4]),
            Err(Error::Arguments)
        );
        assert!(Kernel::parse(&data, "missing").is_err());
        for n in 0..offset(&data, 40).unwrap() + half(&data, 60).unwrap() * 64 {
            assert!(Kernel::parse(&data[..n], "vector_add").is_err());
            assert!(single_entry(&data[..n]).is_err());
        }
        let mut corrupted = data;
        corrupted[48] = 80;
        assert!(matches!(
            Kernel::parse(&corrupted, "vector_add"),
            Err(Error::Unsupported)
        ));
        corrupted[48] = 75;
        corrupted[40..48].fill(255);
        assert!(Kernel::parse(&corrupted, "vector_add").is_err());
    }
}
