//! Silent background GitHub Releases update checker using native Windows WinHttp.

pub const RELEASES_URL: &str =
    "https://github.com/asploko/MEE6-Dynamic-Insland-by-hansuke/releases/latest";

/// Compare semver strings like `"3.1.0"` vs `"3.0.0"`. Returns true if `latest > current`.
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let clean = s.trim().trim_start_matches(['v', 'V']);
        let mut parts = clean.split('.');
        let a = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        let b = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        let c = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        (a, b, c)
    };
    parse(latest) > parse(current)
}

/// Extract `"tag_name":"vX.Y.Z"` from GitHub Releases JSON without pulling in serde_json.
pub fn extract_tag_name(json: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let idx = json.find(key)?;
    let rest = &json[idx + key.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    let stripped = after_colon.strip_prefix('"')?;
    let end = stripped.find('"')?;
    Some(stripped[..end].to_string())
}

/// Fetch latest release tag from GitHub API and return `Some(tag)` if newer than `current_version`.
#[cfg(target_os = "windows")]
pub fn check_latest_release(current_version: &str) -> Option<String> {
    let body = winhttp_get(
        "api.github.com",
        "/repos/asploko/MEE6-Dynamic-Insland-by-hansuke/releases/latest",
    )?;
    let tag = extract_tag_name(&body)?;
    if is_newer_version(&tag, current_version) {
        Some(tag)
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
pub fn check_latest_release(_current_version: &str) -> Option<String> {
    None
}

#[cfg(target_os = "windows")]
fn winhttp_get(host: &str, path: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
        WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let to_wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let ua = to_wide("MEE6-Dynamic-Insland-by-hansuke");
    let host_w = to_wide(host);
    let path_w = to_wide(path);
    let method_w = to_wide("GET");

    unsafe {
        let session = WinHttpOpen(
            PCWSTR(ua.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), 443, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return None;
        }
        let req = WinHttpOpenRequest(
            conn,
            PCWSTR(method_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return None;
        }

        let mut body = Vec::new();
        let ok = WinHttpSendRequest(req, None, None, 0, 0, 0).is_ok()
            && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok();

        if ok {
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                    break;
                }
                let mut chunk = vec![0u8; avail.min(8192) as usize];
                let mut read: u32 = 0;
                if WinHttpReadData(req, chunk.as_mut_ptr() as *mut _, chunk.len() as u32, &mut read)
                    .is_err()
                    || read == 0
                {
                    break;
                }
                body.extend_from_slice(&chunk[..read as usize]);
                if body.len() > 65_536 {
                    break;
                }
            }
        }

        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);

        if body.is_empty() {
            None
        } else {
            String::from_utf8(body).ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_compare_and_tag_parse() {
        assert!(is_newer_version("v3.1.0", "3.0.0"));
        assert!(!is_newer_version("v3.0.0", "3.0.0"));
        assert!(!is_newer_version("v2.9.9", "3.0.0"));
        let sample = r#"{"id":1,"tag_name":"v3.2.0","name":"Release"}"#;
        assert_eq!(extract_tag_name(sample).as_deref(), Some("v3.2.0"));
    }
}
