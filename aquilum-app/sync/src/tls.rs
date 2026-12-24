//! Rustls client configuration shared by core, sync and plugin HTTP agents.
//!
//! Bundled webpki roots stay available everywhere; on desktop platforms the
//! OS trust store is merged on top so corporate/antivirus root certificates
//! (and `SSL_CERT_FILE`/`SSL_CERT_DIR`) work without weakening fallback TLS.

use std::sync::{Arc, OnceLock};

use rustls::RootCertStore;

fn root_store(
    native: impl IntoIterator<Item = rustls::pki_types::CertificateDer<'static>>,
) -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    roots.add_parsable_certificates(native);
    roots
}

#[cfg(not(target_os = "android"))]
fn native_roots() -> Vec<rustls::pki_types::CertificateDer<'static>> {
    rustls_native_certs::load_native_certs().unwrap_or_default()
}

#[cfg(target_os = "android")]
fn native_roots() -> Vec<rustls::pki_types::CertificateDer<'static>> {
    Vec::new()
}

/// Cached rustls configuration used by every Milly HTTPS agent.
pub fn config() -> Arc<rustls::ClientConfig> {
    static CONFIG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let roots = root_store(native_roots());
            Arc::new(
                rustls::ClientConfig::builder()
                    .with_root_certificates(roots)
                    .with_no_client_auth(),
            )
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_roots_remain_when_native_roots_are_missing_or_invalid() {
        let baseline = root_store(Vec::new());
        assert!(!baseline.is_empty(), "webpki roots must always be bundled");
        assert!(
            root_store(vec![rustls::pki_types::CertificateDer::from(vec![0, 1, 2])]).len()
                >= baseline.len()
        );
    }

    #[test]
    fn shared_config_is_cached() {
        assert!(Arc::ptr_eq(&config(), &config()));
    }

    #[cfg(not(target_os = "android"))]
    #[test]
    fn desktop_native_roots_are_merged_without_losing_bundled_roots() {
        let baseline = root_store(Vec::new()).len();
        let merged = root_store(native_roots());
        assert!(merged.len() >= baseline);
    }
}
