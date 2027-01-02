//! Compact repeated UI strings and IR operands in the standalone GUI image.
//! A magic greater than the maximum config length distinguishes older raw images.
const MAGIC: &[u8; 4] = b"IPK1";

fn literal(out: &mut Vec<u8>, bytes: &[u8]) {
    for chunk in bytes.chunks(128) {
        out.push((chunk.len() - 1) as u8);
        out.extend_from_slice(chunk);
    }
}

pub(super) fn pack(raw: Vec<u8>) -> Vec<u8> {
    if raw.len() < 64 || raw.len() > u32::MAX as usize {
        return raw;
    }
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    let mut last = vec![usize::MAX; 16384];
    let (mut start, mut pos) = (0, 0);
    while pos + 4 <= raw.len() {
        let word = u32::from_le_bytes(raw[pos..pos + 4].try_into().unwrap());
        let slot = (word.wrapping_mul(0x9e37_79b1) >> 18) as usize;
        let prev = std::mem::replace(&mut last[slot], pos);
        let mut len = 0;
        if prev < pos && pos - prev <= u16::MAX as usize {
            while len < 131 && pos + len < raw.len() && raw[prev + len] == raw[pos + len] {
                len += 1;
            }
        }
        if len < 4 {
            pos += 1;
            continue;
        }
        literal(&mut out, &raw[start..pos]);
        out.push(128 | (len - 4) as u8);
        out.extend_from_slice(&((pos - prev) as u16).to_le_bytes());
        pos += len;
        start = pos;
    }
    literal(&mut out, &raw[start..]);
    if out.len() < raw.len() {
        out
    } else {
        raw
    }
}

pub(super) fn unpack(data: &[u8], cap: usize) -> Result<std::borrow::Cow<'_, [u8]>, String> {
    const BAD: &str = "invalid packed application payload";
    if data.len() > cap {
        return Err(BAD.into());
    }
    if !data.starts_with(MAGIC) {
        return Ok(data.into());
    }
    let size = u32::from_le_bytes(data.get(4..8).ok_or(BAD)?.try_into().unwrap()) as usize;
    if size > cap || size <= data.len() {
        return Err(BAD.into());
    }
    let mut out = Vec::with_capacity(size);
    let mut bytes = &data[8..];
    while let Some((&tag, rest)) = bytes.split_first() {
        if tag < 128 {
            let len = tag as usize + 1;
            if len > size - out.len() {
                return Err(BAD.into());
            }
            out.extend_from_slice(rest.get(..len).ok_or(BAD)?);
            bytes = &rest[len..];
        } else {
            let len = (tag & 127) as usize + 4;
            let back = u16::from_le_bytes(rest.get(..2).ok_or(BAD)?.try_into().unwrap()) as usize;
            if back == 0 || back > out.len() || len > size - out.len() {
                return Err(BAD.into());
            }
            for _ in 0..len {
                out.push(out[out.len() - back]);
            }
            bytes = &rest[2..];
        }
    }
    if out.len() != size {
        return Err(BAD.into());
    }
    Ok(out.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_packed_and_truncated_images() {
        for n in [0, 1, 63, 64, 128, 131, 256, 4096, 65537] {
            let raw = vec![42; n];
            let image = pack(raw.clone());
            assert!(image.len() <= n);
            assert_eq!(unpack(&image, n).unwrap().as_ref(), raw.as_slice());
            if n >= 64 {
                assert!(image.len() < n);
                assert!(unpack(&image[..image.len() - 1], n).is_err());
                assert!(unpack(&image, n - 1).is_err());
            }
        }
        let raw = (0..=255).cycle().take(2304).collect::<Vec<u8>>();
        let image = pack(raw.clone());
        assert_eq!(unpack(&image, 2304).unwrap().as_ref(), raw.as_slice());
        for bad in [b"IPK1\x20\0\0\0\x80\0\0", b"IPK1\x20\0\0\0\x80\x01\0"] {
            assert!(unpack(bad, 1024).is_err());
        }
    }
}
