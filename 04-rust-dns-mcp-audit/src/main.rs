//! Zero-dependency Rust CLI & Read-Only MCP server for email security DNS auditing (MX/SPF/DMARC).
//! - Parallel scanning with `std::thread::scope`
//! - Read-only, zero external crates, minimal attack surface (ISO/IEC 42001 friendly)
//!
//! Usage:
//!   rust-email-sec-audit example.com iana.org
//!   rust-email-sec-audit --mcp

use std::env;
use std::io::{self, BufRead, Write};
use std::process::Command;
use std::thread;

#[derive(Debug, Clone)]
struct DomainReport {
    domain: String,
    mx_count: usize,
    has_spf: bool,
    has_dmarc: bool,
    status: &'static str,
}

fn is_valid_domain(domain: &str) -> bool {
    !domain.is_empty()
        && domain.len() <= 253
        && domain.contains('.')
        && domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && !domain.starts_with('-')
        && !domain.ends_with('-')
}

fn run_nslookup(record_type: &str, target: &str) -> String {
    let out = Command::new("nslookup")
        .arg(format!("-type={}", record_type))
        .arg(target)
        .output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => String::new(),
    }
}

fn audit_domain(domain: &str) -> DomainReport {
    let clean = domain.trim().to_ascii_lowercase();
    if !is_valid_domain(&clean) {
        return DomainReport {
            domain: clean,
            mx_count: 0,
            has_spf: false,
            has_dmarc: false,
            status: "INVALID_DOMAIN",
        };
    }

    let mx_out = run_nslookup("MX", &clean);
    let txt_out = run_nslookup("TXT", &clean);
    let dmarc_out = run_nslookup("TXT", &format!("_dmarc.{}", clean));

    let mx_count = mx_out
        .lines()
        .filter(|l| {
            let low = l.to_ascii_lowercase();
            low.contains("mail exchanger") || low.contains("mx preference")
        })
        .count();
    let has_spf = txt_out.to_ascii_lowercase().contains("v=spf1");
    let has_dmarc = dmarc_out.to_ascii_lowercase().contains("v=dmarc1");

    let status = if mx_count > 0 && has_spf && has_dmarc {
        "OK"
    } else if has_spf || has_dmarc {
        "PARTIAL"
    } else {
        "MISSING_CONTROLS"
    };

    DomainReport {
        domain: clean,
        mx_count,
        has_spf,
        has_dmarc,
        status,
    }
}

fn report_to_json(r: &DomainReport) -> String {
    format!(
        "{{\"domain\":\"{}\",\"mx_records\":{},\"has_spf\":{},\"has_dmarc\":{},\"status\":\"{}\"}}",
        r.domain, r.mx_count, r.has_spf, r.has_dmarc, r.status
    )
}

fn extract_json_string(line: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\":", key);
    let idx = line.find(&pattern)?;
    let rest = line[idx + pattern.len()..].trim_start();
    if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"')?;
        return Some(stripped[..end].to_string());
    }
    None
}

fn extract_json_id(line: &str) -> String {
    if let Some(idx) = line.find("\"id\":") {
        let rest = line[idx + 5..].trim_start();
        let end = rest
            .find(|c: char| c == ',' || c == '}' || c.is_whitespace())
            .unwrap_or(rest.len());
        let id = &rest[..end];
        if !id.is_empty() {
            return id.to_string();
        }
    }
    "null".to_string()
}

fn run_mcp_stdio() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line_res in stdin.lock().lines() {
        let Ok(line) = line_res else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id = extract_json_id(trimmed);

        if trimmed.contains("\"method\":\"initialize\"") || trimmed.contains("\"method\": \"initialize\"") {
            let resp = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"rust-email-sec-audit\",\"version\":\"0.1.0\"}}}}}}\n",
                id
            );
            let _ = stdout.write_all(resp.as_bytes());
            let _ = stdout.flush();
        } else if trimmed.contains("\"method\":\"tools/list\"") || trimmed.contains("\"method\": \"tools/list\"") {
            let resp = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"tools\":[{{\"name\":\"audit_domain_policy_ro\",\"description\":\"Read-only DNS email security check (MX, SPF, DMARC) in pure Rust.\",\"inputSchema\":{{\"type\":\"object\",\"properties\":{{\"domain\":{{\"type\":\"string\"}}}},\"required\":[\"domain\"]}}}}]}}}}\n",
                id
            );
            let _ = stdout.write_all(resp.as_bytes());
            let _ = stdout.flush();
        } else if trimmed.contains("\"method\":\"tools/call\"") || trimmed.contains("\"method\": \"tools/call\"") {
            let domain = extract_json_string(trimmed, "domain").unwrap_or_default();
            let rep = audit_domain(&domain);
            let text = report_to_json(&rep).replace('"', "\\\"");
            let resp = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}]}}}}\n",
                id, text
            );
            let _ = stdout.write_all(resp.as_bytes());
            let _ = stdout.flush();
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: rust-email-sec-audit <domain1> [domain2 ...] | --mcp");
        std::process::exit(1);
    }
    if args.len() == 1 && args[0] == "--mcp" {
        run_mcp_stdio();
        return;
    }

    let reports: Vec<DomainReport> = thread::scope(|s| {
        let handles: Vec<_> = args.iter().map(|d| s.spawn(move || audit_domain(d))).collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });

    let items: Vec<String> = reports.iter().map(report_to_json).collect();
    println!("[{}]", items.join(","));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_domain_names() {
        assert!(is_valid_domain("example.com"));
        assert!(!is_valid_domain("invalid;rm -rf /"));
        assert!(!is_valid_domain("-bad.com"));
        assert!(!is_valid_domain("nodot"));
    }

    #[test]
    fn rejects_invalid_domain_safely() {
        let r = audit_domain("bad;whoami");
        assert_eq!(r.status, "INVALID_DOMAIN");
    }
}
