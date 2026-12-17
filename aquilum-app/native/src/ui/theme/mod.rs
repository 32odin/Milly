mod colors;
mod contrast;
mod density;
mod fonts;
#[cfg(test)]
mod tests;

pub use colors::*;
pub use contrast::*;
pub use density::*;
pub use fonts::*;

#[cfg(test)]
pub fn test_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
