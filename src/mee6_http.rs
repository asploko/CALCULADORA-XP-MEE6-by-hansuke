//! One native asynchronous HTTP client per search. Dropping a pending GET cancels it.
use std::time::{Duration, Instant};
use windows::{
    core::{Result, HSTRING},
    Foundation::{AsyncStatus, IAsyncOperationWithProgress, Uri},
    Storage::Streams::DataReader,
    Web::Http::{Filters::*, HttpClient, HttpProgress, HttpResponseMessage},
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
};

pub struct Runtime;
impl Runtime {
    pub fn init() -> Result<Self> {
        unsafe {
            RoInitialize(RO_INIT_MULTITHREADED)?;
        }
        Ok(Self)
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}

pub struct Client(HttpClient);
impl Client {
    pub fn new() -> Result<Self> {
        let filter = HttpBaseProtocolFilter::new()?;
        filter.SetAllowUI(false)?;
        filter.SetAllowAutoRedirect(false)?;
        filter.SetCookieUsageBehavior(HttpCookieUsageBehavior::NoCookies)?;
        filter.SetAutomaticDecompression(true)?;
        let cache = filter.CacheControl()?;
        cache.SetReadBehavior(HttpCacheReadBehavior::NoCache)?;
        cache.SetWriteBehavior(HttpCacheWriteBehavior::NoCache)?;
        let http = HttpClient::Create(&filter)?;
        http.DefaultRequestHeaders()?.TryAppendWithoutValidation(
            &"User-Agent".into(),
            &concat!("MEE6-Dynamic-Insland/", env!("CARGO_PKG_VERSION")).into(),
        )?;
        Ok(Self(http))
    }
    pub fn get(&self, url: &str) -> Result<Request> {
        let uri = Uri::CreateUri(&HSTRING::from(url))?;
        let op = self.0.GetAsync(&uri)?;
        Ok(Request {
            op,
            started: Instant::now(),
        })
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.0.Close();
    }
}

pub struct Response {
    pub status: u32,
    pub retry_after: Option<u64>,
    pub body: Vec<u8>,
}
pub struct Request {
    op: IAsyncOperationWithProgress<HttpResponseMessage, HttpProgress>,
    started: Instant,
}
impl Request {
    pub fn ready(&self) -> bool {
        self.started.elapsed() >= Duration::from_secs(60)
            || self.op.Status().ok() != Some(AsyncStatus::Started)
    }
    pub fn finish(self) -> Option<Response> {
        let msg = self.op.GetResults().ok()?;
        let status = msg.StatusCode().ok()?.0 as u32;
        let retry_after = msg.Headers().ok()?.RetryAfter().ok().and_then(|header| {
            if let Some(delta) = header.Delta().ok().and_then(|d| d.Value().ok()) {
                return Some((delta.Duration.max(0) as u64).div_ceil(10_000_000));
            }
            let date = header.Date().ok()?.Value().ok()?;
            // Windows DateTime counts 100 ns ticks from 1601, UTC.
            let unix = date.UniversalTime / 10_000_000 - 11_644_473_600;
            Some(unix.saturating_sub(chrono::Utc::now().timestamp()).max(0) as u64)
        });
        let mut body = Vec::new();
        if status == 200 {
            // GetAsync completes after the response body is buffered.
            let buf = msg.Content().ok()?.ReadAsBufferAsync().ok()?.get().ok()?;
            let len = buf.Length().ok()? as usize;
            if len > 4 * 1024 * 1024 {
                return None;
            }
            body.resize(len, 0);
            DataReader::FromBuffer(&buf)
                .ok()?
                .ReadBytes(&mut body)
                .ok()?;
        }
        Some(Response {
            status,
            retry_after,
            body,
        })
    }
}
impl Drop for Request {
    fn drop(&mut self) {
        if self.op.Status().ok() == Some(AsyncStatus::Started) {
            let _ = self.op.Cancel();
        }
    }
}
