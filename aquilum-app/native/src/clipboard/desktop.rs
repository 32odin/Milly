use std::sync::{Mutex, TryLockError};

static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

fn access<T>(work: impl FnOnce(&mut arboard::Clipboard) -> Option<T>) -> Option<T> {
    let mut guard = match CLIPBOARD.try_lock() {
        Ok(guard) => guard,
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(TryLockError::WouldBlock) => return None,
    };
    if guard.is_none() {
        *guard = arboard::Clipboard::new().map_err(|error| report!("буфер обмена недоступен: {error}")).ok();
    }
    work(guard.as_mut()?)
}

fn with<T>(work: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>) -> Option<T> {
    access(|clipboard| match work(clipboard) {
        Ok(value) => Some(value),
        Err(arboard::Error::ContentNotAvailable) => None,
        Err(error) => {
            report!("буфер обмена: {error}");
            None
        }
    })
}

pub fn copy(text: impl Into<String>) -> bool {
    with(|clipboard| clipboard.set_text(text.into())).is_some()
}

pub fn text() -> Option<String> {
    with(arboard::Clipboard::get_text)
}

#[cfg(target_os = "linux")]
pub fn select(text: String) {
    use arboard::{LinuxClipboardKind::Primary, SetExtLinux};
    with(|clipboard| clipboard.set().clipboard(Primary).text(text));
}

#[cfg(not(target_os = "linux"))]
pub fn select(_text: String) {}

#[cfg(target_os = "linux")]
pub fn selection() -> Option<String> {
    use arboard::{GetExtLinux, LinuxClipboardKind::Primary};
    with(|clipboard| clipboard.get().clipboard(Primary).text())
}

#[cfg(not(target_os = "linux"))]
pub fn selection() -> Option<String> {
    None
}

#[cfg(target_os = "windows")]
mod cf_html {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW};
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::core::PCWSTR;

    const START: &str = "<!--StartFragment-->";
    const END: &str = "<!--EndFragment-->";

    pub(super) fn read() -> Option<String> {
        let name: Vec<u16> = "HTML Format\0".encode_utf16().collect();
        unsafe {
            let format = RegisterClipboardFormatW(PCWSTR(name.as_ptr()));
            if format == 0 {
                return None;
            }
            OpenClipboard(None).ok()?;
            let result = read_format(format);
            let _ = CloseClipboard();
            result
        }
    }

    unsafe fn read_format(format: u32) -> Option<String> {
        unsafe {
            let handle = GetClipboardData(format).ok()?;
            if handle.0.is_null() {
                return None;
            }
            let memory = HGLOBAL(handle.0);
            let ptr = GlobalLock(memory) as *const u8;
            if ptr.is_null() {
                return None;
            }
            let len = GlobalSize(memory);
            let bytes = std::slice::from_raw_parts(ptr, len).to_vec();
            let _ = GlobalUnlock(memory);
            decode(&bytes)
        }
    }

    fn trim_nuls(mut bytes: &[u8]) -> &[u8] {
        while bytes.last() == Some(&0) {
            bytes = &bytes[..bytes.len() - 1];
        }
        bytes
    }

    fn is_utf16(bytes: &[u8]) -> bool {
        if bytes.starts_with(&[0xFF, 0xFE]) {
            return true;
        }
        let sample = &bytes[..bytes.len().min(128)];
        let pairs = sample.len() / 2;
        let zeros = sample.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
        pairs > 0 && zeros * 2 > pairs
    }

    fn utf16(bytes: &[u8]) -> Option<String> {
        let body = bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(bytes);
        let units: Vec<u16> = body.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
        let mut text = String::from_utf16(&units).ok()?;
        while text.ends_with('\0') {
            text.pop();
        }
        Some(text)
    }

    fn offset(text: &str, key: &str) -> Option<usize> {
        text.lines()
            .take_while(|line| !line.starts_with('<'))
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                (name.trim() == key).then(|| value.trim().parse().ok()).flatten()
            })
    }

    fn by_offsets(text: &str) -> Option<String> {
        let start = offset(text, "StartFragment")?;
        let end = offset(text, "EndFragment")?;
        let fragment = text.get(start..end)?;
        fragment.contains('<').then(|| fragment.to_owned())
    }

    fn marked(text: &str) -> Option<String> {
        let start = text.find(START)? + START.len();
        let end = text[start..].find(END).map_or(text.len(), |at| start + at);
        let fragment = &text[start..end];
        fragment.contains('<').then(|| fragment.to_owned())
    }

    fn after_header(text: &str) -> Option<String> {
        let at = ["<html", "<!DOCTYPE", "<meta", "<"].into_iter().find_map(|needle| text.find(needle))?;
        let fragment = &text[at..];
        fragment.contains('<').then(|| fragment.to_owned())
    }

    pub(super) fn decode(bytes: &[u8]) -> Option<String> {
        if bytes.is_empty() {
            return None;
        }
        if is_utf16(bytes) {
            let text = utf16(bytes)?;
            return marked(&text).or_else(|| after_header(&text)).filter(|html| !html.trim().is_empty());
        }
        let trimmed = trim_nuls(bytes);
        if trimmed.is_empty() {
            return None;
        }
        if let Ok(text) = std::str::from_utf8(trimmed) {
            let fragment = by_offsets(text).or_else(|| marked(text)).or_else(|| after_header(text));
            return fragment.filter(|html| !html.trim().is_empty());
        }
        let text = String::from_utf8_lossy(trimmed);
        marked(&text)
            .or_else(|| after_header(&text))
            .filter(|html| !html.trim().is_empty())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn packet(fragment: &str) -> String {
            let header = "Version:0.9\r\nStartHTML:0000000000\r\nEndHTML:0000000000\r\nStartFragment:0000000000\r\nEndFragment:0000000000\r\n";
            let body = "<html>\r\n<body>\r\n<!--StartFragment-->";
            let tail = "<!--EndFragment-->\r\n</body>\r\n</html>";
            let start_html = header.len();
            let start_fragment = start_html + body.len();
            let end_fragment = start_fragment + fragment.len();
            let end_html = end_fragment + tail.len();
            let header = format!(
                "Version:0.9\r\nStartHTML:{start_html:010}\r\nEndHTML:{end_html:010}\r\nStartFragment:{start_fragment:010}\r\nEndFragment:{end_fragment:010}\r\n"
            );
            format!("{header}{body}{fragment}{tail}")
        }

        #[test]
        fn a_utf8_clipboard_fragment_is_extracted_by_offsets() {
            let html = "<h2>🔴 Критические проблемы</h2><table><tr><th>#</th><th>Проблема</th></tr></table>";
            assert_eq!(decode(packet(html).as_bytes()).as_deref(), Some(html));
        }

        #[test]
        fn a_fragment_is_found_from_markers_without_offsets() {
            let html = "<h2>Заголовок</h2><p>Текст</p>";
            let raw = format!("Version:0.9\r\nSourceURL:https://example.test/\r\n<!--StartFragment-->{html}<!--EndFragment-->");
            assert_eq!(decode(raw.as_bytes()).as_deref(), Some(html));
        }

        #[test]
        fn invalid_offsets_fall_back_to_the_fragment_markers() {
            let html = "<h3>Пункт</h3><p>Текст</p>";
            let raw = format!("Version:0.9\r\nStartFragment:000000001\r\nEndFragment:000000002\r\n<!--StartFragment-->{html}<!--EndFragment-->");
            assert_eq!(decode(raw.as_bytes()).as_deref(), Some(html));
        }

        #[test]
        fn utf16_clipboard_html_is_decoded() {
            let html = "<h2>Заголовок</h2><table><tr><td>ячейка</td></tr></table>";
            let raw = packet(html);
            let mut bytes = vec![0xFF, 0xFE];
            for unit in raw.encode_utf16() {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
            assert_eq!(decode(&bytes).as_deref(), Some(html));
        }

        #[test]
        fn plain_or_empty_clipboard_data_is_rejected() {
            assert_eq!(decode(b""), None);
            assert_eq!(decode(b"\0\0\0"), None);
            assert_eq!(decode(b"plain text without tags"), None);
        }
    }
}

pub fn html() -> Option<String> {
    #[cfg(target_os = "windows")]
    if let Some(html) = cf_html::read() {
        return Some(html);
    }
    access(|clipboard| clipboard.get().html().ok())
}

pub fn png() -> Option<Vec<u8>> {
    let image = with(arboard::Clipboard::get_image)?;
    let rgba = image::RgbaImage::from_raw(image.width as u32, image.height as u32, image.bytes.into_owned())?;
    let mut out = std::io::Cursor::new(Vec::new());
    rgba.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

pub fn release() {
    if let Ok(mut guard) = CLIPBOARD.lock() {
        guard.take();
    }
}
