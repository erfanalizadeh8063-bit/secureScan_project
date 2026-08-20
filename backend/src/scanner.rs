use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use scraper::{Html, Selector};
use std::collections::HashMap;
use std::net::IpAddr;
use url::Url;

const DEFAULT_RESPONSE_BODY_LIMIT: usize = 2 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;

/// Represents the result of a website scan.
#[allow(dead_code)]
#[derive(Debug, serde::Serialize, Clone)]
pub struct ScanResult {
    pub url: String,
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub security_findings: Vec<String>,
}

/// Performs a simple HTTP request and analyzes basic security aspects.
#[allow(dead_code)]
pub async fn scan_target(target: &str) -> Result<ScanResult> {
    let url = normalize_target(target);
    let mut current = Url::parse(&url).context("invalid target URL")?;

    let timeout_ms: u64 = std::env::var("HTTP_TIMEOUT_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10_000);

    let client = Client::builder()
        .user_agent("SecureScan/0.1 (+https://securascan.local)")
        .timeout(std::time::Duration::from_millis(timeout_ms))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .context("building reqwest client")?;

    let mut redirect_count = 0;
    let resp = loop {
        validate_target_url(&current).await?;
        let response = client
            .get(current.clone())
            .send()
            .await
            .context("target request failed")?;

        if !response.status().is_redirection() {
            break response;
        }

        if redirect_count >= MAX_REDIRECTS {
            anyhow::bail!("redirect limit exceeded");
        }

        let location = response
            .headers()
            .get(reqwest::header::LOCATION)
            .context("redirect response omitted Location header")?
            .to_str()
            .context("redirect Location header is invalid")?;
        current = current
            .join(location)
            .context("invalid redirect destination")?;
        redirect_count += 1;
    };

    let status = resp.status().as_u16();
    let headers = resp
        .headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect::<HashMap<_, _>>();

    let body_limit = std::env::var("RESPONSE_BODY_LIMIT_BYTES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_RESPONSE_BODY_LIMIT);

    if resp
        .content_length()
        .is_some_and(|content_length| content_length > body_limit as u64)
    {
        anyhow::bail!("response body exceeds configured size limit");
    }

    let mut bytes = Vec::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("reading target response")?;
        if bytes.len().saturating_add(chunk.len()) > body_limit {
            anyhow::bail!("response body exceeds configured size limit");
        }
        bytes.extend_from_slice(&chunk);
    }
    let body = String::from_utf8_lossy(&bytes);
    let mut findings = analyze_html(current.as_str(), &body, &headers);

    if !(200..=399).contains(&status) {
        findings.push(format!("Non-OK HTTP status: {}", status));
    }

    if current.scheme() != "https" {
        findings.push("Target is not using HTTPS (heuristic)".to_string());
    }

    Ok(ScanResult {
        url: current.to_string(),
        status,
        headers,
        security_findings: findings,
    })
}

/// Validate a target immediately before each outbound request.
pub async fn validate_target_url(url: &Url) -> Result<()> {
    if !matches!(url.scheme(), "http" | "https") {
        anyhow::bail!("only HTTP and HTTPS targets are allowed");
    }
    if !url.username().is_empty() || url.password().is_some() {
        anyhow::bail!("target URLs must not include credentials");
    }

    let host = url.host_str().context("target URL has no host")?;
    if is_blocked_hostname(host) {
        anyhow::bail!("local and metadata targets are not allowed");
    }

    let port = url
        .port_or_known_default()
        .context("target URL has no port")?;
    let addresses: Vec<IpAddr> = tokio::net::lookup_host((host, port))
        .await
        .context("target host could not be resolved")?
        .map(|socket| socket.ip())
        .collect();

    if addresses.is_empty() {
        anyhow::bail!("target host did not resolve to an address");
    }
    if addresses.into_iter().any(is_blocked_ip) {
        anyhow::bail!("target resolves to a non-public address");
    }

    Ok(())
}

fn is_blocked_hostname(host: &str) -> bool {
    let normalized = host.trim_end_matches('.').to_ascii_lowercase();
    normalized == "localhost"
        || normalized.ends_with(".localhost")
        || matches!(
            normalized.as_str(),
            "metadata.google.internal" | "metadata" | "instance-data"
        )
}

fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let octets = ip.octets();
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_multicast()
                || ip.is_broadcast()
                || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        }
        IpAddr::V6(ip) => {
            ip.is_loopback()
                || ip.is_unicast_link_local()
                || ip.is_unique_local()
                || ip.is_unspecified()
                || ip.is_multicast()
                || ip
                    .to_ipv4_mapped()
                    .is_some_and(|mapped| is_blocked_ip(mapped.into()))
        }
    }
}

/// Ensure the target has a scheme; default to https:// when missing.
#[allow(dead_code)]
fn normalize_target(t: &str) -> String {
    let t = t.trim();
    if t.starts_with("http://") || t.starts_with("https://") {
        t.to_string()
    } else {
        format!("https://{}", t)
    }
}

/// Analyzes HTML and HTTP headers for common security findings.
#[allow(dead_code)]
fn analyze_html(_url: &str, body: &str, headers: &HashMap<String, String>) -> Vec<String> {
    let mut findings = Vec::new();

    let security_headers = [
        "content-security-policy",
        "x-frame-options",
        "x-xss-protection",
        "strict-transport-security",
        "x-content-type-options",
        "referrer-policy",
    ];
    for h in &security_headers {
        if !headers.contains_key(&h.to_string()) {
            findings.push(format!("Missing header: {}", h));
        }
    }

    let document = Html::parse_document(body);
    let form_selector = Selector::parse("form").unwrap();
    let forms_count = document.select(&form_selector).count();
    if forms_count > 0 {
        findings.push(format!("Found {} HTML form(s).", forms_count));
    }

    let meta_selector = Selector::parse("meta[name]").unwrap();
    for meta in document.select(&meta_selector) {
        if let Some(name) = meta.value().attr("name") {
            if name.to_lowercase().contains("generator") {
                if let Some(content) = meta.value().attr("content") {
                    findings.push(format!("Technology info: {}", content));
                }
            }
        }
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECURITY_HEADERS: [&str; 6] = [
        "content-security-policy",
        "x-frame-options",
        "x-xss-protection",
        "strict-transport-security",
        "x-content-type-options",
        "referrer-policy",
    ];

    #[test]
    fn normalize_target_trims_input_and_adds_https() {
        assert_eq!(
            normalize_target("  example.com/path  "),
            "https://example.com/path"
        );
    }

    #[test]
    fn normalize_target_preserves_existing_http_schemes() {
        assert_eq!(normalize_target("http://example.com"), "http://example.com");
        assert_eq!(
            normalize_target("https://example.com"),
            "https://example.com"
        );
    }

    #[test]
    fn analyze_html_reports_missing_headers_forms_and_generator_metadata() {
        let body = r#"
            <html>
              <head><meta name="generator" content="Example CMS 1.0"></head>
              <body><form></form><form></form></body>
            </html>
        "#;

        let findings = analyze_html("https://example.com", body, &HashMap::new());

        for header in SECURITY_HEADERS {
            assert!(
                findings.contains(&format!("Missing header: {header}")),
                "expected a finding for {header}"
            );
        }
        assert!(findings.contains(&"Found 2 HTML form(s).".to_string()));
        assert!(findings.contains(&"Technology info: Example CMS 1.0".to_string()));
    }

    #[test]
    fn analyze_html_does_not_report_present_security_headers() {
        let headers = SECURITY_HEADERS
            .into_iter()
            .map(|header| (header.to_string(), "configured".to_string()))
            .collect();

        let findings = analyze_html("https://example.com", "<html></html>", &headers);

        assert!(!findings
            .iter()
            .any(|finding| finding.starts_with("Missing header:")));
    }

    #[test]
    fn blocks_local_and_metadata_hostnames() {
        assert!(is_blocked_hostname("localhost"));
        assert!(is_blocked_hostname("service.localhost."));
        assert!(is_blocked_hostname("metadata.google.internal"));
        assert!(!is_blocked_hostname("example.com"));
    }

    #[test]
    fn blocks_non_public_ip_ranges() {
        for address in [
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.100.100.200",
            "::1",
            "fc00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
        ] {
            assert!(is_blocked_ip(address.parse().unwrap()), "{address}");
        }
        assert!(!is_blocked_ip("93.184.216.34".parse().unwrap()));
    }

    #[tokio::test]
    async fn rejects_loopback_and_credentialed_targets() {
        let loopback = Url::parse("http://127.0.0.1/admin").unwrap();
        assert!(validate_target_url(&loopback).await.is_err());

        let credentialed = Url::parse("https://user:password@example.com").unwrap();
        assert!(validate_target_url(&credentialed).await.is_err());

        let unsupported = Url::parse("ftp://example.com/file").unwrap();
        assert!(validate_target_url(&unsupported).await.is_err());
    }
}
