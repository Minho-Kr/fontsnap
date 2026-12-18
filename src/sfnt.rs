//! Minimal sfnt helpers: split one face out of a TrueType/OpenType collection.

use anyhow::{bail, Result};

fn be_u16(d: &[u8], o: usize) -> Result<u16> {
    match d.get(o..o + 2) {
        Some(b) => Ok(u16::from_be_bytes([b[0], b[1]])),
        None => bail!("truncated font data at {o}"),
    }
}

fn be_u32(d: &[u8], o: usize) -> Result<u32> {
    match d.get(o..o + 4) {
        Some(b) => Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]])),
        None => bail!("truncated font data at {o}"),
    }
}

/// Build a standalone sfnt (TTF/OTF) containing face `index` of a `ttcf` collection.
/// Table data is copied (shared tables duplicated) and offsets rewritten.
pub fn extract_face(data: &[u8], index: u32) -> Result<Vec<u8>> {
    if !data.starts_with(b"ttcf") {
        bail!("not a font collection");
    }
    let num_fonts = be_u32(data, 8)?;
    if index >= num_fonts {
        bail!("face index {index} out of range (collection has {num_fonts})");
    }
    let off = be_u32(data, 12 + 4 * index as usize)? as usize;
    let sfnt_version = be_u32(data, off)?;
    let num_tables = be_u16(data, off + 4)? as usize;

    let mut records = Vec::with_capacity(num_tables);
    for i in 0..num_tables {
        let r = off + 12 + 16 * i;
        let tag = data.get(r..r + 4).map(|t| t.to_vec()).unwrap_or_default();
        let checksum = be_u32(data, r + 4)?;
        let t_off = be_u32(data, r + 8)? as usize;
        let t_len = be_u32(data, r + 12)? as usize;
        if data.get(t_off..t_off + t_len).is_none() {
            bail!("table out of bounds");
        }
        records.push((tag, checksum, t_off, t_len));
    }

    let mut out = Vec::new();
    out.extend_from_slice(&sfnt_version.to_be_bytes());
    out.extend_from_slice(&(num_tables as u16).to_be_bytes());
    let mut pow = 1usize;
    let mut sel = 0u16;
    while pow * 2 <= num_tables {
        pow *= 2;
        sel += 1;
    }
    let search_range = (pow * 16) as u16;
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&sel.to_be_bytes());
    out.extend_from_slice(&((num_tables * 16) as u16).wrapping_sub(search_range).to_be_bytes());

    let mut data_off = 12 + 16 * num_tables;
    let mut body = Vec::new();
    for (tag, checksum, t_off, t_len) in &records {
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum.to_be_bytes());
        out.extend_from_slice(&(data_off as u32).to_be_bytes());
        out.extend_from_slice(&(*t_len as u32).to_be_bytes());
        body.extend_from_slice(&data[*t_off..t_off + t_len]);
        let pad = (4 - t_len % 4) % 4;
        body.extend(std::iter::repeat_n(0u8, pad));
        data_off += t_len + pad;
    }
    out.extend_from_slice(&body);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_from_synthetic_collection() {
        // Build a fake collection with one face holding one 3-byte table "test".
        let mut ttc = Vec::new();
        ttc.extend_from_slice(b"ttcf");
        ttc.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        ttc.extend_from_slice(&1u32.to_be_bytes());
        ttc.extend_from_slice(&16u32.to_be_bytes()); // face offset
        // offset table at 16
        ttc.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        ttc.extend_from_slice(&1u16.to_be_bytes());
        ttc.extend_from_slice(&[0, 16, 0, 0, 0, 0]);
        // record at 28; table data at 44
        ttc.extend_from_slice(b"test");
        ttc.extend_from_slice(&7u32.to_be_bytes());
        ttc.extend_from_slice(&44u32.to_be_bytes());
        ttc.extend_from_slice(&3u32.to_be_bytes());
        ttc.extend_from_slice(b"abc");
        let out = extract_face(&ttc, 0).unwrap();
        assert_eq!(&out[0..4], &0x0001_0000u32.to_be_bytes());
        assert_eq!(be_u16(&out, 4).unwrap(), 1);
        assert_eq!(&out[12..16], b"test");
        assert_eq!(be_u32(&out, 20).unwrap(), 28); // new offset = 12 + 16
        assert_eq!(&out[28..31], b"abc");
        assert_eq!(out.len(), 32); // padded to 4
        assert!(extract_face(&ttc, 1).is_err());
    }
}
