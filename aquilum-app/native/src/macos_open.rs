//! macOS open-file/open-URL Apple events for `CFBundleDocumentTypes` and `milly://`.
//!
//! LaunchServices delivers files to `application:openURLs:` instead of argv,
//! both on a fresh launch and when Milly is already running. The delegate turns
//! those URLs into the same in-process request queue used by instance IPC.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSApplication, NSApplicationDelegate};
use objc2_foundation::{MainThreadMarker, NSArray, NSObject, NSObjectProtocol, NSURL};

static WAKE: OnceLock<Arc<dyn Fn() + Send + Sync>> = OnceLock::new();

define_class!(
    // SAFETY: NSObject has no subclassing requirements and the delegate has no Drop.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = ()]
    struct OpenFilesDelegate;

    // SAFETY: NSObjectProtocol has no safety requirements.
    unsafe impl NSObjectProtocol for OpenFilesDelegate {}

    // SAFETY: NSApplicationDelegate has no safety requirements.
    unsafe impl NSApplicationDelegate for OpenFilesDelegate {
        // SAFETY: The signature matches `application:openURLs:`.
        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _application: &NSApplication, urls: &NSArray<NSURL>) {
            handle_urls(urls);
        }
    }
);

impl OpenFilesDelegate {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: NSObject's init has this signature.
        unsafe { msg_send![super(this), init] }
    }
}

fn handle_urls(urls: &NSArray<NSURL>) {
    let mut open = Vec::new();
    let mut capture = None;
    for url in urls.iter() {
        let scheme = url
            .scheme()
            .map(|scheme| scheme.to_string().to_ascii_lowercase());
        match scheme.as_deref() {
            Some("file") => {
                if let Some(path) = url.path() {
                    open.push(PathBuf::from(path.to_string()));
                }
            }
            Some("milly") => {
                if let Some(text) = url.absoluteString()
                    && let Ok(Some(parsed)) = aquilum_core::capture::parse_uri(&text.to_string())
                {
                    capture = Some(parsed);
                }
            }
            _ => {}
        }
    }
    if open.is_empty() && capture.is_none() {
        return;
    }
    crate::instance::push_request(crate::instance::Request {
        vault: None,
        open,
        capture,
    });
    if let Some(wake) = WAKE.get() {
        wake();
    }
}

/// Install the AppKit delegate once the winit event loop (and NSApplication)
/// exist. The delegate is leaked because NSApplication holds it weakly.
pub fn install(wake: Arc<dyn Fn() + Send + Sync>) {
    if WAKE.set(wake).is_err() {
        return;
    }
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let delegate: &'static Retained<OpenFilesDelegate> =
        Box::leak(Box::new(OpenFilesDelegate::new(mtm)));
    app.setDelegate(Some(ProtocolObject::from_ref(&**delegate)));
}
