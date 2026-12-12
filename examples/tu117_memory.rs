//! Run through validation/verify_cuda_memory.py for display checks and timeouts.
use nvidia_userspace_re::cuda_context::{Context, ContextError, MemoryKind};
use std::io::{Read, Write};

fn fd_count() -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().count()
}

fn main() -> Result<(), ContextError> {
    let before = fd_count();
    let context = Context::create(0)?;
    assert!(
        !std::fs::read_to_string("/proc/self/maps")
            .unwrap()
            .contains("libcuda.so")
    );
    assert!(matches!(
        context.allocate(MemoryKind::Device, 0),
        Err(ContextError::InvalidSize)
    ));
    let baseline = fd_count();
    for arg in std::env::args().skip(1) {
        let size: usize = arg.parse().unwrap();
        assert!((1..=1 << 20).contains(&size));
        let mut input = vec![0; size];
        std::io::stdin().read_exact(&mut input).unwrap();
        let mut host = context.allocate(MemoryKind::PinnedHost, size)?;
        let mut device = context.allocate(MemoryKind::Device, size)?;
        assert!(host.gpu_address().abs_diff(device.gpu_address()) >= size as u64);
        assert!(matches!(
            host.write(size, &[0]),
            Err(ContextError::OutOfBounds)
        ));
        assert!(matches!(
            device.read(usize::MAX, &mut [0]),
            Err(ContextError::OutOfBounds)
        ));
        host.write(0, &input)?;
        let mut copy = vec![0; size];
        host.read(0, &mut copy)?;
        device.write(0, &copy)?;
        host.write(0, &vec![0; size])?;
        copy.fill(0);
        device.read(0, &mut copy)?;
        device.free()?;
        host.write(0, &copy)?;
        copy.fill(0);
        host.read(0, &mut copy)?;
        host.free()?;
        std::io::stdout().write_all(&copy).unwrap();
        assert_eq!(fd_count(), baseline);
    }
    drop(context);
    assert_eq!(fd_count(), before);
    Ok(())
}
