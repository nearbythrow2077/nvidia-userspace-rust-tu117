//! Bounded ELF64 reader for simple SM75 ptxas kernels with scalar parameters.
//! This extracts data for inspection. It performs no relocation or launch.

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
            || half(data, 16)? != 2
            || half(data, 18)? != 190
            || half(data, 52)? != 64
            || half(data, 58)? != 64
        {
            return Err(Error::InvalidElf);
        }
        if word(data, 48)? & 0xff != 75 {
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

/// Identify a single scalar SM75 kernel and validate its code and parameters.
/// Reject multiple entries and executable relocations until linking is supported.
pub fn single_entry(data: &[u8]) -> Result<&str> {
    let elf = Elf::parse(data)?;
    let mut entry = None;
    for header in elf.sections.as_chunks::<64>().0 {
        let tail = elf
            .names
            .get(word(header, 0)? as usize..)
            .ok_or(Error::InvalidElf)?;
        let name = std::ffi::CStr::from_bytes_until_nul(tail).map_err(|_| Error::InvalidElf)?;
        if matches!(word(header, 4)?, 4 | 9) && !name.to_bytes().starts_with(b".rel.debug") {
            return Err(Error::Unsupported);
        }
        if let Some(symbol) = name.to_bytes().strip_prefix(b".text.") {
            if entry.is_some() || symbol.is_empty() {
                return Err(Error::Unsupported);
            }
            entry = Some(std::str::from_utf8(symbol).map_err(|_| Error::Unsupported)?);
        }
    }
    let entry = entry.ok_or(Error::MissingSection)?;
    Kernel::parse(data, entry)?;
    Ok(entry)
}

#[derive(Debug)]
pub struct Kernel<'a> {
    pub text: &'a [u8],
    pub registers: u8,
    bank: &'a [u8],
    arguments: Vec<Range<usize>>,
}

impl<'a> Kernel<'a> {
    /// Parse the SM75 entry's code and constant-bank parameter layout.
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
        let arguments = layout(info, bank.len())?;
        Ok(Self {
            text,
            registers: (flags >> 24) as u8,
            bank,
            arguments,
        })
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

fn layout(mut info: &[u8], bank_size: usize) -> Result<Vec<Range<usize>>> {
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
            (4, 0x0a) if len == 8 && window.is_none() => {
                window = Some((half(payload, 4)?, half(payload, 6)?));
            }
            (3, 0x19) if size.is_none() => size = Some(value),
            (4, 0x17) if len == 12 => {
                // Only the scalar CBANK forms observed in the SM75 fixture.
                let width = match word(payload, 8)? {
                    0x11f000 => 4,
                    0x21f000 => 8,
                    _ => return Err(Error::Unsupported),
                };
                fields.push((half(payload, 4)?, half(payload, 6)?, width));
            }
            (_, 0x0a | 0x19 | 0x17) => return Err(Error::Metadata),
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
    Ok(ranges)
}

/// Select the first uncompressed SM75 ELF in a CUDA 12 fatbinary payload.
/// Skip PTX and other architectures, respecting record padding.
pub fn sm75_image(mut records: &[u8]) -> Result<&[u8]> {
    while !records.is_empty() {
        let kind = half(records, 0)?;
        let header = word(records, 4)? as usize;
        let padded = offset(records, 8)?;
        if header < 32 || !header.is_multiple_of(8) || !padded.is_multiple_of(8) {
            return Err(Error::InvalidElf);
        }
        let body = region(records, header, padded)?;
        if kind == 2 && word(records, 28)? == 75 && body.starts_with(b"\x7fELF") {
            return Ok(body);
        }
        records = &records[header + padded..];
    }
    Err(Error::Unsupported)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fatbin_records() {
        let mut data = [0u8; 80];
        for (i, arch) in [(0, 70), (40, 75)] {
            data[i] = 2;
            data[i + 4] = 32;
            data[i + 8] = 8;
            data[i + 28] = arch;
            data[i + 32..i + 36].copy_from_slice(b"\x7fELF");
        }
        assert_eq!(sm75_image(&data), Ok(&data[72..]));
        for i in 0..data.len() {
            assert!(sm75_image(&data[..i]).is_err());
        }
        data[40 + 4] = 0;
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
