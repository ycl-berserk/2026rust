pub fn roundtrip_wide(data: &[u16]) -> Vec<u16> {
    roundtrip_impl(data)
}

#[cfg(windows)]
fn roundtrip_impl(data: &[u16]) -> Vec<u16> {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    // from_wide 会把未配对的 surrogate 作为 WTF-8 保留下来，
    // encode_wide 再原样还原成 UTF-16 码元，因此逐码元一致。
    let wide = OsString::from_wide(data);
    wide.as_os_str().encode_wide().collect()
}

#[cfg(unix)]
fn roundtrip_impl(data: &[u16]) -> Vec<u16> {
    use std::ffi::OsString;
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};

    let bytes = to_wtf8(data);
    let value = OsString::from_vec(bytes);
    from_wtf8(value.as_os_str().as_bytes())
}

#[cfg(not(any(windows, unix)))]
fn roundtrip_impl(data: &[u16]) -> Vec<u16> {
    data.to_vec()
}

#[cfg(unix)]
fn to_wtf8(data: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        let first = data[i];
        if (0xD800..=0xDBFF).contains(&first) {
            if let Some(&second) = data.get(i + 1) {
                if (0xDC00..=0xDFFF).contains(&second) {
                    let cp = 0x10000u32
                        + (((first as u32) - 0xD800) << 10)
                        + ((second as u32) - 0xDC00);
                    push_wtf8(&mut out, cp);
                    i += 2;
                    continue;
                }
            }
        }
        push_wtf8(&mut out, first as u32);
        i += 1;
    }
    out
}

#[cfg(unix)]
fn push_wtf8(out: &mut Vec<u8>, cp: u32) {
    match cp {
        0..=0x7F => out.push(cp as u8),
        0x80..=0x7FF => {
            out.push(0xC0 | (cp >> 6) as u8);
            out.push(0x80 | (cp & 0x3F) as u8);
        }
        0x800..=0xFFFF => {
            out.push(0xE0 | (cp >> 12) as u8);
            out.push(0x80 | ((cp >> 6) & 0x3F) as u8);
            out.push(0x80 | (cp & 0x3F) as u8);
        }
        _ => {
            out.push(0xF0 | (cp >> 18) as u8);
            out.push(0x80 | ((cp >> 12) & 0x3F) as u8);
            out.push(0x80 | ((cp >> 6) & 0x3F) as u8);
            out.push(0x80 | (cp & 0x3F) as u8);
        }
    }
}

#[cfg(unix)]
fn from_wtf8(bytes: &[u8]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let cp = if b0 < 0x80 {
            i += 1;
            b0 as u32
        } else if b0 & 0xE0 == 0xC0 {
            let b1 = (bytes[i + 1] & 0x3F) as u32;
            i += 2;
            (((b0 & 0x1F) as u32) << 6) | b1
        } else if b0 & 0xF0 == 0xE0 {
            let b1 = (bytes[i + 1] & 0x3F) as u32;
            let b2 = (bytes[i + 2] & 0x3F) as u32;
            i += 3;
            (((b0 & 0x0F) as u32) << 12) | (b1 << 6) | b2
        } else {
            let b1 = (bytes[i + 1] & 0x3F) as u32;
            let b2 = (bytes[i + 2] & 0x3F) as u32;
            let b3 = (bytes[i + 3] & 0x3F) as u32;
            i += 4;
            (((b0 & 0x07) as u32) << 18) | (b1 << 12) | (b2 << 6) | b3
        };
        if cp <= 0xFFFF {
            out.push(cp as u16);
        } else {
            let rest = cp - 0x10000;
            out.push(0xD800 | (rest >> 10) as u16);
            out.push(0xDC00 | (rest & 0x3FF) as u16);
        }
    }
    out
}
