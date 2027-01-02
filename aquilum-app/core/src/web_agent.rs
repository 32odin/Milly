use std::net::ToSocketAddrs;
use std::time::Duration;
use ureq::{Agent, AgentBuilder};

const TIMEOUT: Duration = Duration::from_secs(5);
pub const TRANSFER_TIMEOUT: Duration = Duration::from_secs(60);

pub fn web_agent(purpose: &str) -> Agent {
    agent(purpose, TIMEOUT)
}

pub fn web_agent_for(purpose: &str, url: &str) -> Agent {
    agent_for(purpose, TIMEOUT, url)
}

/// For addresses taken from a note: every hop, redirects included, must reach a
/// public host. A proxy resolves hosts itself, so it is left to decide.
pub fn public_agent_for(purpose: &str, url: &str) -> Agent {
    let proxy = milly_sync::proxy::for_url(url);
    let direct = proxy.is_none();
    let mut builder = builder(purpose, TIMEOUT, proxy);
    if direct {
        builder = builder.resolver(|address: &str| {
            address
                .to_socket_addrs()
                .and_then(crate::public_net::public_only)
        });
    }
    builder.build()
}

pub fn agent(purpose: &str, timeout: Duration) -> Agent {
    build(purpose, timeout, milly_sync::proxy::from_env())
}

pub fn agent_for(purpose: &str, timeout: Duration, url: &str) -> Agent {
    build(purpose, timeout, milly_sync::proxy::for_url(url))
}

fn build(purpose: &str, timeout: Duration, proxy: Option<ureq::Proxy>) -> Agent {
    builder(purpose, timeout, proxy).build()
}

fn builder(purpose: &str, timeout: Duration, proxy: Option<ureq::Proxy>) -> AgentBuilder {
    let mut builder = AgentBuilder::new()
        .tls_config(milly_sync::tls::config())
        .timeout_connect(TIMEOUT)
        .timeout_read(timeout)
        .max_idle_connections_per_host(crate::sync::TRANSFERS)
        .user_agent(&format!(
            "Milly/{} (local-first notes; {purpose})",
            env!("CARGO_PKG_VERSION")
        ));
    if let Some(proxy) = proxy {
        builder = builder.proxy(proxy);
    }
    builder
}
