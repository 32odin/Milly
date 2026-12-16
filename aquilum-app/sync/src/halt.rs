use milly_content::content::Content;

use crate::remote::{Delta, Remote, RemoteFile, RemoteResult};
use crate::watch::Watch;
use std::io::{self, Write};
use std::ops::Range;

pub struct Halt<'a, T> {
    pub inner: T,
    pub watch: &'a dyn Watch,
}

impl<T> Halt<'_, T> {
    fn check(&self) -> io::Result<()> {
        if self.watch.stopped() { Err(io::Error::other("синхронизация остановлена")) } else { Ok(()) }
    }
}

impl Content for Halt<'_, &dyn Content> {
    fn byte_len(&self) -> usize {
        self.inner.byte_len()
    }

    fn read(&self, range: Range<usize>, visit: &mut dyn FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
        self.check()?;
        self.inner.read(range, visit)
    }
}

impl Write for Halt<'_, &mut dyn Write> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.check()?;
        self.inner.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl Remote for Halt<'_, &dyn Remote> {
    fn snapshot(&self) -> RemoteResult<(String, Vec<RemoteFile>)> {
        self.inner.snapshot()
    }

    fn find(&self, path: &str) -> RemoteResult<Option<RemoteFile>> {
        self.inner.find(path)
    }

    fn delta(&self, cursor: &str) -> RemoteResult<Option<Delta>> {
        self.inner.delta(cursor)
    }

    fn changed(&self, cursor: &str) -> RemoteResult<bool> {
        self.inner.changed(cursor)
    }

    fn download(&self, file: &RemoteFile, out: &mut dyn Write) -> RemoteResult<()> {
        self.inner.download(file, &mut Halt { inner: out, watch: self.watch })
    }

    fn upload(&self, path: &str, content: &dyn Content, modified: u64, replaces: Option<&RemoteFile>) -> RemoteResult<RemoteFile> {
        self.inner.upload(path, &Halt { inner: content, watch: self.watch }, modified, replaces)
    }

    fn delete(&self, file: &RemoteFile) -> RemoteResult<()> {
        self.inner.delete(file)
    }

    fn checksum(&self, content: &dyn Content) -> io::Result<String> {
        self.inner.checksum(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Large, Progress, Size};
    use std::sync::atomic::{AtomicBool, Ordering};

    struct Flag(AtomicBool);
    impl Watch for Flag {
        fn measured(&self, _: Vec<Large>, _: Size) {}
        fn progress(&self, _: Progress) {}
        fn stopped(&self) -> bool {
            self.0.load(Ordering::Relaxed)
        }
    }

    #[test]
    fn halt_checks_watch_before_reading_content() {
        let flag = Flag(AtomicBool::new(false));
        let text = "hello";
        let halt = Halt { inner: &text as &dyn Content, watch: &flag };
        assert_eq!(halt.byte_len(), 5);
        let mut bytes = Vec::new();
        halt.read(0..5, &mut |chunk| {
            bytes.extend_from_slice(chunk);
            Ok(())
        })
        .unwrap();
        assert_eq!(bytes, b"hello");
        flag.0.store(true, Ordering::Relaxed);
        assert!(halt.read(0..5, &mut |_| Ok(())).is_err());
    }
}
