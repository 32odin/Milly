//! Environment proxy resolution with `NO_PROXY` support.
//!
//! Milly only configures proxies on its own HTTP agents, so local MCP/loopback
//! requests stay direct even when `HTTP_PROXY` is set in the environment.

use ureq::Proxy;

fn normalize_host(host: &str) -> String {
    host.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_ascii_lowercase()
}

fn is_loopback(host: &str) -> bool {
    host == "localhost" || host == "127.0.0.1" || host == "::1"
}

fn split_host_port(entry: &str) -> (String, Option<u16>) {
    if let Some(rest) = entry.strip_prefix('[')
        && let Some((host, tail)) = rest.split_once(']')
    {
        let port = tail.strip_prefix(':').and_then(|port| port.parse().ok());
        return (host.to_owned(), port);
    }
    let colons = entry.bytes().filter(|&byte| byte == b':').count();
    if colons == 1
        && let Some((host, port)) = entry.split_once(':')
        && let Ok(port) = port.parse()
    {
        return (host.to_owned(), Some(port));
    }
    (entry.to_owned(), None)
}

fn no_proxy_matches(host: &str, port: Option<u16>, list: &str) -> bool {
    for raw in list.split([',', ' ', ';']) {
        let mut entry = raw.trim().to_ascii_lowercase();
        if entry.is_empty() {
            continue;
        }
        if entry == "*" {
            return true;
        }
        for prefix in ["http://", "https://"] {
            if let Some(rest) = entry.strip_prefix(prefix) {
                entry = rest.trim_end_matches('/').to_owned();
            }
        }
        let (entry_host, entry_port) = split_host_port(&entry);
        if let Some(entry_port) = entry_port
            && Some(entry_port) != port
        {
            continue;
        }
        let entry_host = entry_host.trim_start_matches('.');
        if entry_host.is_empty() {
            continue;
        }
        if host == entry_host || host.ends_with(&format!(".{entry_host}")) {
            return true;
        }
    }
    false
}

fn first_value(lookup: &impl Fn(&str) -> Option<String>, keys: &[&str]) -> Option<String> {
    keys.iter()
        .filter_map(|key| lookup(key))
        .map(|value| value.trim().to_owned())
        .find(|value| !value.is_empty())
}

fn select(url: Option<&str>, lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    if let Some(url) = url {
        let parsed = url::Url::parse(url).ok()?;
        let scheme = parsed.scheme().to_ascii_lowercase();
        if scheme != "http" && scheme != "https" {
            return None;
        }
        let host = normalize_host(parsed.host_str()?);
        if is_loopback(&host) {
            return None;
        }
        if let Some(no_proxy) = lookup("NO_PROXY").or_else(|| lookup("no_proxy"))
            && no_proxy_matches(&host, parsed.port_or_known_default(), &no_proxy)
        {
            return None;
        }
        let keys: &[&str] = if scheme == "https" {
            &[
                "HTTPS_PROXY",
                "https_proxy",
                "ALL_PROXY",
                "all_proxy",
                "HTTP_PROXY",
                "http_proxy",
            ]
        } else {
            &["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"]
        };
        return first_value(&lookup, keys);
    }
    if let Some(no_proxy) = lookup("NO_PROXY").or_else(|| lookup("no_proxy"))
        && no_proxy
            .split([',', ' ', ';'])
            .any(|entry| entry.trim() == "*")
    {
        return None;
    }
    first_value(
        &lookup,
        &[
            "HTTPS_PROXY",
            "https_proxy",
            "ALL_PROXY",
            "all_proxy",
            "HTTP_PROXY",
            "http_proxy",
        ],
    )
}

fn parse(raw: String) -> Option<Proxy> {
    if let Ok(proxy) = Proxy::new(&raw) {
        return Some(proxy);
    }
    let rest = raw.strip_prefix("https://")?;
    Proxy::new(format!("http://{rest}")).ok()
}

/// Proxy from the environment for an agent that does not know the request URL.
pub fn from_env() -> Option<Proxy> {
    select(None, |key| std::env::var(key).ok()).and_then(parse)
}

/// Proxy from the environment for a URL, honouring loopback bypass and `NO_PROXY`.
pub fn for_url(url: &str) -> Option<Proxy> {
    select(Some(url), |key| std::env::var(key).ok()).and_then(parse)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> + use<> {
        let map: std::collections::HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect();
        move |key: &str| map.get(key).cloned()
    }

    #[test]
    fn scheme_specific_proxy_wins_and_falls_back_to_all_proxy() {
        let configured = env(&[
            ("HTTPS_PROXY", "http://proxy:8080"),
            ("ALL_PROXY", "http://all:8080"),
            ("HTTP_PROXY", "http://plain:8080"),
        ]);
        assert_eq!(
            select(Some("https://github.com/a"), &configured).as_deref(),
            Some("http://proxy:8080")
        );
        assert_eq!(
            select(Some("http://example.com/a"), &configured).as_deref(),
            Some("http://plain:8080")
        );
        let all = env(&[("ALL_PROXY", "http://all:8080")]);
        assert_eq!(
            select(Some("https://github.com/a"), &all).as_deref(),
            Some("http://all:8080")
        );
        assert_eq!(select(None, &all).as_deref(), Some("http://all:8080"));
    }

    #[test]
    fn no_proxy_bypasses_exact_domains_subdomains_ports_and_wildcard() {
        let list = "localhost, .example.com, github.com:8443";
        let proxy = env(&[("HTTPS_PROXY", "http://proxy:8080"), ("NO_PROXY", list)]);
        assert_eq!(select(Some("https://api.example.com/a"), &proxy), None);
        assert_eq!(select(Some("https://example.com/a"), &proxy), None);
        assert_eq!(select(Some("https://github.com:8443/a"), &proxy), None);
        assert_eq!(
            select(Some("https://github.com:9443/a"), &proxy).as_deref(),
            Some("http://proxy:8080")
        );
        assert_eq!(
            select(Some("https://notexample.com/a"), &proxy).as_deref(),
            Some("http://proxy:8080")
        );
        let wildcard = env(&[("HTTPS_PROXY", "http://proxy:8080"), ("NO_PROXY", "*")]);
        assert_eq!(select(Some("https://github.com/a"), &wildcard), None);
        assert_eq!(select(None, &wildcard), None);
    }

    #[test]
    fn loopback_and_non_http_urls_are_never_proxied() {
        let proxy = env(&[
            ("HTTPS_PROXY", "http://proxy:8080"),
            ("HTTP_PROXY", "http://proxy:8080"),
        ]);
        assert_eq!(select(Some("http://127.0.0.1:8080/mcp"), &proxy), None);
        assert_eq!(select(Some("http://localhost:9000/"), &proxy), None);
        assert_eq!(select(Some("http://[::1]:9000/"), &proxy), None);
        assert_eq!(select(Some("file:///tmp/a"), &proxy), None);
    }

    #[test]
    fn proxy_urls_accept_https_scheme_and_invalid_values_are_ignored() {
        assert!(parse("http://user:pass@proxy:8080".into()).is_some());
        assert!(parse("https://proxy:8443".into()).is_some());
        assert!(parse("fakeproto://proxy".into()).is_none());
        assert!(parse("http://user@proxy".into()).is_none());
    }

    #[test]
    fn from_env_skips_empty_variables() {
        let map = env(&[("HTTPS_PROXY", "  "), ("HTTP_PROXY", "http://proxy:8080")]);
        assert_eq!(select(None, &map).as_deref(), Some("http://proxy:8080"));
        let wildcard = env(&[("HTTP_PROXY", "http://proxy:8080"), ("NO_PROXY", "*")]);
        assert_eq!(select(None, &wildcard), None);
    }
}
