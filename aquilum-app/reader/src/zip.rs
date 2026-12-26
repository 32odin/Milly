use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};

const MAX_ENTRY: usize = 64 * 1024 * 1024;
const MAX_TOTAL: usize = 256 * 1024 * 1024;
const END: u32 = 0x0605_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const LOCAL: u32 = 0x0403_4b50;

struct Entry {
    method: u16,
    flags: u16,
    crc: u32,
    compressed: usize,
    size: usize,
    local: usize,
}

pub struct Zip {
    data: Vec<u8>,
    entries: HashMap<String, Entry>,
    total: AtomicUsize,
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn reserve_total(total: &AtomicUsize, bytes: usize) -> bool {
    total
        .try_update(Ordering::AcqRel, Ordering::Acquire, |used| {
            used.checked_add(bytes).filter(|next| *next <= MAX_TOTAL)
        })
        .is_ok()
}

impl Zip {
    pub fn new(data: Vec<u8>) -> Option<Zip> {
        let end = (0..data.len().saturating_sub(21))
            .rev()
            .take(65_557)
            .find(|&i| u32_at(&data, i) == Some(END))?;
        let count = u16_at(&data, end + 10)? as usize;
        let mut at = u32_at(&data, end + 16)? as usize;
        let mut entries = HashMap::new();
        entries.try_reserve(count).ok()?;
        for _ in 0..count {
            if u32_at(&data, at)? != CENTRAL {
                return None;
            }
            let flags = u16_at(&data, at + 8)?;
            let method = u16_at(&data, at + 10)?;
            let crc = u32_at(&data, at + 16)?;
            let compressed = u32_at(&data, at + 20)? as usize;
            let size = u32_at(&data, at + 24)? as usize;
            let name_len = u16_at(&data, at + 28)? as usize;
            let extra_len = u16_at(&data, at + 30)? as usize;
            let comment_len = u16_at(&data, at + 32)? as usize;
            let local = u32_at(&data, at + 42)? as usize;
            let name_end = at.checked_add(46)?.checked_add(name_len)?;
            let name = String::from_utf8_lossy(data.get(at + 46..name_end)?).into_owned();
            entries.insert(
                name,
                Entry {
                    method,
                    flags,
                    crc,
                    compressed,
                    size,
                    local,
                },
            );
            at = name_end
                .checked_add(extra_len)?
                .checked_add(comment_len)?;
        }
        Some(Zip {
            data,
            entries,
            total: AtomicUsize::new(0),
        })
    }

    pub fn size(&self, name: &str) -> Option<usize> {
        self.entries.get(name).map(|e| e.size)
    }

    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let entry = self.entries.get(name)?;
        if entry.size > MAX_ENTRY || entry.compressed > MAX_ENTRY {
            return None;
        }
        if entry.flags & 0x1 != 0 {
            return None;
        }
        let at = entry.local;
        if u32_at(&self.data, at)? != LOCAL {
            return None;
        }
        let local_flags = u16_at(&self.data, at + 6)?;
        let local_method = u16_at(&self.data, at + 8)?;
        if local_method != entry.method || local_flags & 0x1 != 0 {
            return None;
        }
        if local_flags & 0x8 == 0
            && (u32_at(&self.data, at + 18)? as usize != entry.compressed
                || u32_at(&self.data, at + 22)? as usize != entry.size)
        {
            return None;
        }
        let start = at
            .checked_add(30)?
            .checked_add(u16_at(&self.data, at + 26)? as usize)?
            .checked_add(u16_at(&self.data, at + 28)? as usize)?;
        let end = start.checked_add(entry.compressed)?;
        let raw = self.data.get(start..end)?;
        if !reserve_total(&self.total, entry.size) {
            return None;
        }
        match entry.method {
            0 => {
                if raw.len() != entry.size {
                    return None;
                }
                let mut out = Vec::new();
                out.try_reserve(raw.len()).ok()?;
                out.extend_from_slice(raw);
                check_crc(entry.crc, &out).then_some(out)
            }
            8 => {
                let mut decoder = flate2::read::DeflateDecoder::new(raw);
                let mut out = Vec::new();
                out.try_reserve(entry.size.min(64 * 1024)).ok()?;
                let mut buffer = [0u8; 16 * 1024];
                loop {
                    let read = decoder.read(&mut buffer).ok()?;
                    if read == 0 {
                        break;
                    }
                    let next = out.len().checked_add(read)?;
                    if next > entry.size || next > MAX_ENTRY {
                        return None;
                    }
                    out.try_reserve(read).ok()?;
                    out.extend_from_slice(&buffer[..read]);
                }
                (out.len() == entry.size && check_crc(entry.crc, &out)).then_some(out)
            }
            _ => None,
        }
    }
}

fn check_crc(expected: u32, data: &[u8]) -> bool {
    let mut crc = flate2::Crc::new();
    crc.update(data);
    crc.sum() == expected
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crc32(data: &[u8]) -> u32 {
        let mut crc = flate2::Crc::new();
        crc.update(data);
        crc.sum()
    }

    fn build_zip(
        name: &str,
        method: u16,
        payload: &[u8],
        declared: usize,
        crc: u32,
        local_method: u16,
    ) -> Vec<u8> {
        let mut zip = Vec::new();
        zip.extend_from_slice(&LOCAL.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&local_method.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(declared as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name.as_bytes());
        zip.extend_from_slice(payload);

        let central = zip.len();
        zip.extend_from_slice(&CENTRAL.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&method.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(declared as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(name.as_bytes());

        zip.extend_from_slice(&END.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&((30 + name.len() + payload.len()) as u32).to_le_bytes());
        zip.extend_from_slice(&(central as u32).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip
    }

    fn stored_zip(name: &str, data: &[u8], declared: usize, local_method: u16) -> Vec<u8> {
        build_zip(name, 0, data, declared, crc32(data), local_method)
    }

    fn deflated_zip(name: &str, data: &[u8], declared: usize) -> Vec<u8> {
        use std::io::Write;
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data).unwrap();
        let compressed = encoder.finish().unwrap();
        build_zip(name, 8, &compressed, declared, crc32(data), 8)
    }

    #[test]
    fn oversized_or_mismatched_entries_are_rejected() {
        let oversized = stored_zip("big", b"x", MAX_ENTRY + 1, 0);
        assert!(Zip::new(oversized).unwrap().read("big").is_none());

        let mismatched = stored_zip("data", b"abc", 10, 0);
        assert!(Zip::new(mismatched).unwrap().read("data").is_none());

        let wrong_local = stored_zip("data", b"abc", 3, 8);
        assert!(Zip::new(wrong_local).unwrap().read("data").is_none());

        let bad_crc = build_zip("data", 0, b"abc", 3, 0, 0);
        assert!(Zip::new(bad_crc).unwrap().read("data").is_none());
    }

    #[test]
    fn deflated_entries_stop_at_the_declared_and_absolute_limits() {
        let data = vec![0u8; 128 * 1024];
        let zip = Zip::new(deflated_zip("bomb", &data, 1024)).unwrap();
        assert!(zip.read("bomb").is_none(), "actual output larger than declared is rejected");

        let zip = Zip::new(deflated_zip("ok", &data, data.len())).unwrap();
        assert_eq!(zip.read("ok").unwrap().len(), data.len());
    }

    #[test]
    fn cumulative_unpacked_bytes_are_limited() {
        let zip = Zip::new(stored_zip("data", b"abc", 3, 0)).unwrap();
        assert_eq!(zip.read("data").as_deref(), Some(b"abc".as_slice()));
        zip.total.store(MAX_TOTAL, Ordering::Release);
        assert!(zip.read("data").is_none());
    }
}
