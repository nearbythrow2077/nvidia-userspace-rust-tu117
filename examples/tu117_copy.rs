//! Run through validation/verify_cuda_memory.py --copy for preflight and hard timeouts.
use nvidia_userspace_re::cuda_context::{Context, ContextError, MemoryKind};
use std::io::{Read, Write};

fn main() -> Result<(), ContextError> {
    let ctx = Context::create_for_copy(0)?;
    let mut queue = ctx.copy_queue()?;
    assert!(
        !std::fs::read_to_string("/proc/self/maps")
            .unwrap()
            .contains("libcuda.so")
    );
    queue.synchronize()?;
    let mut host = ctx.allocate(MemoryKind::PinnedHost, 65538)?;
    let mut first = ctx.allocate(MemoryKind::Device, 65538)?;
    let mut second = ctx.allocate(MemoryKind::Device, 65538)?;
    assert!(matches!(
        queue.fill(&mut first, 65538, 1, 1),
        Err(ContextError::OutOfBounds)
    ));
    let mut cases = 0;
    for arg in std::env::args().skip(1) {
        let size: u32 = arg.parse().unwrap();
        assert!((1..=65536).contains(&size));
        let mut data = vec![0; size as usize];
        std::io::stdin().read_exact(&mut data).unwrap();
        let mut readback = vec![0; size as usize + 2];
        second.write(0, &readback)?;
        queue.fill(&mut second, 1, 0xa5, size)?;
        second.read(0, &mut readback)?;
        assert_eq!(readback[0], 0);
        assert_eq!(readback[size as usize + 1], 0);
        assert!(readback[1..=size as usize].iter().all(|&byte| byte == 0xa5));
        host.write(0, &data)?;
        queue.copy(&mut first, 1, &host, 0, size)?;
        queue.copy(&mut second, 1, &first, 1, size)?;
        data.fill(0);
        host.write(0, &data)?;
        queue.copy(&mut host, 0, &second, 1, size)?;
        host.read(0, &mut data)?;
        std::io::stdout().write_all(&data).unwrap();
        cases += 1;
    }
    let (_, put) = ctx.gpfifo_indices();
    assert_eq!(put, (1 + 4 * cases) % ctx.gpfifo_entries());
    eprintln!("{} cases, GET/PUT {:?}", cases, ctx.gpfifo_indices());
    Ok(())
}
