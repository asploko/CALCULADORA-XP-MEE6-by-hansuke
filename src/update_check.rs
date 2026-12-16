//! Updates are fetched only from the stable release of the official repository.
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::Command,
};
use tempfile::NamedTempFile;

pub const RELEASES_URL: &str =
    "https://github.com/asploko/MEE6-Dynamic-Insland-by-hansuke/releases/latest";
const REPO: &str = "asploko/MEE6-Dynamic-Insland-by-hansuke";
const EXE: &str = "MEE6-Dynamic-Insland-by-hansuke.exe";

#[derive(Clone)]
pub struct Release {
    pub tag: String,
    size: usize,
    digest: String,
}

fn version(s: &str) -> Option<[u32; 3]> {
    let mut parts = s.strip_prefix('v').unwrap_or(s).split('.');
    let mut result = [0; 3];
    for item in &mut result {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *item = part.parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}

fn parse_release(json: &[u8], current: &str) -> Option<Release> {
    let data: serde_json::Value = serde_json::from_slice(json).ok()?;
    if data["draft"] != false || data["prerelease"] != false {
        return None;
    }
    let tag = data["tag_name"].as_str()?;
    if version(tag)? <= version(current)? {
        return None;
    }
    let asset = data["assets"]
        .as_array()?
        .iter()
        .find(|a| a["name"] == EXE && a["state"] == "uploaded")?;
    let size = usize::try_from(asset["size"].as_u64()?).ok()?;
    let digest = asset["digest"].as_str()?.strip_prefix("sha256:")?;
    if !(1..=64 * 1024 * 1024).contains(&size)
        || digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    Some(Release {
        tag: tag.to_owned(),
        size,
        digest: digest.to_ascii_lowercase(),
    })
}

pub fn check_latest_release(current: &str) -> Option<Release> {
    let data = winhttp_get(
        "api.github.com",
        &format!("/repos/{REPO}/releases/latest"),
        1024 * 1024,
    )?;
    parse_release(&data, current)
}

fn verified(data: &[u8], release: &Release) -> bool {
    data.len() == release.size
        && data.starts_with(b"MZ")
        && format!("{:x}", Sha256::digest(data)) == release.digest
}

pub fn download(release: &Release) -> Result<NamedTempFile, &'static str> {
    let path = format!("/{REPO}/releases/download/{}/{EXE}", release.tag);
    let data = winhttp_get("github.com", &path, release.size).ok_or("Falha no download")?;
    if !verified(&data, release) {
        return Err("Arquivo não passou na verificação");
    }
    let exe = std::env::current_exe().map_err(|_| "Caminho do app indisponível")?;
    let dir = exe.parent().ok_or("Pasta do app indisponível")?;
    let mut staged = NamedTempFile::new_in(dir).map_err(|_| "Sem acesso à pasta do app")?;
    staged
        .write_all(&data)
        .and_then(|_| staged.as_file().sync_all())
        .map_err(|_| "Falha ao salvar o arquivo")?;
    Ok(staged)
}

pub fn install(staged: NamedTempFile) -> io::Result<()> {
    replace(&std::env::current_exe()?, staged, |path| {
        Command::new(path).spawn().map(|_| ())
    })
}

fn replace(
    exe: &Path,
    staged: NamedTempFile,
    start: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let backup = exe.with_extension(concat!("v", env!("CARGO_PKG_VERSION"), ".bak"));
    if backup.try_exists()? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    // Windows permits renaming a running image, but not overwriting its contents.
    fs::rename(exe, &backup)?;
    match staged.persist_noclobber(exe) {
        Err(err) => {
            fs::rename(backup, exe)?;
            Err(err.error)
        }
        Ok(file) => {
            drop(file);
            if let Err(err) = start(exe) {
                fs::rename(backup, exe)?;
                return Err(err);
            }
            Ok(())
        }
    }
}

#[cfg(target_os = "windows")]
fn winhttp_get(host: &str, path: &str, limit: usize) -> Option<Vec<u8>> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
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
        let _ = windows::Win32::Networking::WinHttp::WinHttpSetTimeouts(
            session, 10000, 10000, 15000, 45000,
        );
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
                if WinHttpReadData(
                    req,
                    chunk.as_mut_ptr() as *mut _,
                    chunk.len() as u32,
                    &mut read,
                )
                .is_err()
                    || read == 0
                {
                    break;
                }
                body.extend_from_slice(&chunk[..read as usize]);
                if body.len() > limit {
                    body.clear();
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
            Some(body)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_release_only_and_integrity() {
        let bytes = b"MZexample";
        let mut json = serde_json::json!({"draft":false,"prerelease":false,"tag_name":"v3.10.0",
            "assets":[{"name":EXE,"state":"uploaded","size":bytes.len(),"digest":format!("sha256:{:x}",Sha256::digest(bytes))}]});
        let parse = |j: &serde_json::Value| parse_release(j.to_string().as_bytes(), "3.2.0");
        let release = parse(&json).unwrap();
        assert!(verified(bytes, &release));
        assert!(!verified(b"MZexamplE", &release));
        assert!(!verified(b"MZ", &release));
        for tag in ["v3.2.0", "v3.1.1", "v4.0.0-beta", "v4.0.0/other"] {
            json["tag_name"] = tag.into();
            assert!(parse(&json).is_none());
        }
        json["tag_name"] = "v4.0.0".into();
        json["prerelease"] = true.into();
        assert!(parse(&json).is_none());
        json["prerelease"] = false.into();
        json["assets"][0]["digest"] = serde_json::Value::Null;
        assert!(parse(&json).is_none());
    }

    #[test]
    fn rollback_and_preserve_settings() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("custom.exe");
        let cfg = dir.path().join("settings.ini");
        fs::write(&exe, b"old").unwrap();
        fs::write(&cfg, b"settings").unwrap();
        for fail in [true, false] {
            let mut next = NamedTempFile::new_in(dir.path()).unwrap();
            next.write_all(b"new").unwrap();
            let result = replace(&exe, next, |p| {
                assert_eq!(fs::read(p)?, b"new");
                if fail {
                    Err(io::ErrorKind::PermissionDenied.into())
                } else {
                    Ok(())
                }
            });
            assert_eq!(result.is_err(), fail);
            assert_eq!(fs::read(&exe).unwrap(), if fail { b"old" } else { b"new" });
            assert_eq!(fs::read(&cfg).unwrap(), b"settings");
        }
    }
}
