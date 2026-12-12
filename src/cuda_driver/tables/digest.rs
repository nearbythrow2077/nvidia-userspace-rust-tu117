//! CUDA 12 runtime handshake. Protocol and independent test references
//! are in evidence/cuda/tables.md. MD2 substitution digits from RFC 1319.
const S: [u8; 256] = [
    41, 46, 67, 201, 162, 216, 124, 1, 61, 54, 84, 161, 236, 240, 6, 19, 98, 167, 5, 243, 192, 199,
    115, 140, 152, 147, 43, 217, 188, 76, 130, 202, 30, 155, 87, 60, 253, 212, 224, 22, 103, 66,
    111, 24, 138, 23, 229, 18, 190, 78, 196, 214, 218, 158, 222, 73, 160, 251, 245, 142, 187, 47,
    238, 122, 169, 104, 121, 145, 21, 178, 7, 63, 148, 194, 16, 137, 11, 34, 95, 33, 128, 127, 93,
    154, 90, 144, 50, 39, 53, 62, 204, 231, 191, 247, 151, 3, 255, 25, 48, 179, 72, 165, 181, 209,
    215, 94, 146, 42, 172, 86, 170, 198, 79, 184, 56, 210, 150, 164, 125, 182, 118, 252, 107, 226,
    156, 116, 4, 241, 69, 157, 112, 89, 100, 113, 135, 32, 134, 91, 207, 101, 230, 45, 168, 2, 27,
    96, 37, 173, 174, 176, 185, 246, 28, 70, 97, 105, 52, 64, 126, 15, 85, 71, 163, 35, 221, 81,
    175, 58, 195, 92, 249, 206, 186, 197, 234, 38, 44, 83, 13, 110, 133, 40, 132, 9, 211, 223, 205,
    244, 65, 129, 77, 82, 106, 220, 55, 200, 108, 193, 171, 250, 36, 225, 123, 8, 12, 189, 177, 74,
    120, 136, 149, 139, 227, 99, 232, 109, 233, 203, 213, 254, 59, 0, 29, 57, 242, 239, 183, 14,
    102, 88, 208, 228, 166, 119, 114, 248, 235, 117, 75, 10, 49, 68, 80, 180, 143, 237, 31, 26,
    219, 153, 141, 51, 159, 17, 131, 20,
];

fn compress(state: &mut [u8; 48], block: &[u8]) {
    for i in 0..16 {
        state[i + 16] = block[i];
        state[i + 32] = block[i] ^ state[i];
    }
    let mut prev = 0u8;
    for round in 0..18 {
        for v in state.iter_mut() {
            *v ^= S[prev as usize];
            prev = *v;
        }
        prev = prev.wrapping_add(round);
    }
}

fn md2(mut bytes: Vec<u8>) -> [u8; 16] {
    let pad = 16 - bytes.len() % 16;
    bytes.resize(bytes.len() + pad, pad as u8);
    let mut sum = [0u8; 16];
    let mut state = [0u8; 48];
    for block in bytes.as_chunks::<16>().0 {
        let mut last = sum[15];
        for (v, &b) in sum.iter_mut().zip(block) {
            *v ^= S[(last ^ b) as usize];
            last = *v;
        }
        compress(&mut state, block);
    }
    compress(&mut state, &sum);
    state[..16].try_into().unwrap()
}

pub(super) fn signature(input: &[u8]) -> [u8; 16] {
    const PREFIX: [u8; 16] = [
        0x14, 0x6a, 0xdd, 0xae, 0x53, 0xa9, 0xa7, 0x52, 0xaa, 8, 0x41, 0x36, 0xb, 0xf5, 0x5a, 0x9f,
    ];
    let mut inner = Vec::from(PREFIX.map(|x| x ^ 0x36));
    inner.extend_from_slice(input);
    let mut outer = Vec::from(PREFIX.map(|x| x ^ 0x5c));
    outer.extend(md2(inner));
    md2(outer)
}

#[cfg(test)]
mod tests {
    #[test]
    fn rfc1319_vectors() {
        for (msg, expected) in [
            ("", "8350e5a3e24c153df2275c9f80692773"),
            ("abc", "da853b0d3f88d99b30283a69e6ded6bb"),
            (
                "abcdefghijklmnopqrstuvwxyz",
                "4e8ddff3650292ab5a4108c3aa47940b",
            ),
        ] {
            assert_eq!(
                u128::from_be_bytes(super::md2(msg.as_bytes().to_vec())),
                u128::from_str_radix(expected, 16).unwrap()
            );
        }
    }
}
