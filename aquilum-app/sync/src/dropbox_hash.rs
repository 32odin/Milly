use milly_content::content::Content;
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::io;

const HASH_BLOCK: usize = 4 * 1024 * 1024;

pub fn content_hash(content: &dyn Content) -> io::Result<String> {
    let mut whole = Sha256::new();
    for start in (0..content.byte_len()).step_by(HASH_BLOCK) {
        let mut block = Sha256::new();
        content.read(start..(start + HASH_BLOCK).min(content.byte_len()), &mut |bytes| {
            block.update(bytes);
            Ok(())
        })?;
        whole.update(block.finalize());
    }
    Ok(hex(&whole.finalize()))
}

pub fn hex(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::content_hash;

    #[test]
    fn the_content_hash_follows_the_dropbox_block_scheme() {
        let data: Vec<u8> = (0..9_000_003u32).map(|index| (index % 251) as u8).collect();

        assert_eq!(content_hash(&data.as_slice()).unwrap(), "3059bcac3d0b8a504296934f7b4cc3b6d88cb1e64b003970498407e2ffc4eba2");
        assert_eq!(content_hash(&&[][..]).unwrap(), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
}
