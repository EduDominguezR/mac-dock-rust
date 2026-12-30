//! Cliente HTTP mínimo sobre WinHTTP (TLS del sistema, sin dependencias):
//! GET sin seguir redirecciones, con timeouts por etapa y tope de cuerpo.
//! Es el transporte que usan `Lyrics` e `IslandWeather` en el original
//! vía HttpWebRequest (AllowAutoRedirect=false, Timeout=ReadWriteTimeout).

use crate::wide;

type InternetHandle = isize;
const WINHTTP_ACCESS_TYPE_NO_PROXY: u32 = 1;
const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
const WINHTTP_OPTION_REDIRECT_POLICY: u32 = 77;
const WINHTTP_REDIRECT_POLICY_NEVER: u32 = 0;

extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access_type: u32,
        proxy: *const u16,
        proxy_bypass: *const u16,
        flags: u32,
    ) -> InternetHandle;
    fn WinHttpConnect(
        session: InternetHandle,
        server: *const u16,
        port: u16,
        reserved: u32,
    ) -> InternetHandle;
    fn WinHttpOpenRequest(
        connect: InternetHandle,
        verb: *const u16,
        object: *const u16,
        version: *const u16,
        referrer: *const u16,
        accept_types: *const *const u16,
        flags: u32,
    ) -> InternetHandle;
    fn WinHttpSetTimeouts(
        handle: InternetHandle,
        resolve: i32,
        connect: i32,
        send: i32,
        receive: i32,
    ) -> i32;
    fn WinHttpSetOption(
        handle: InternetHandle,
        option: u32,
        buffer: *const std::ffi::c_void,
        size: u32,
    ) -> i32;
    fn WinHttpSendRequest(
        request: InternetHandle,
        headers: *const u16,
        headers_len: u32,
        optional: *const std::ffi::c_void,
        optional_len: u32,
        total_len: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(request: InternetHandle, reserved: *mut std::ffi::c_void) -> i32;
    fn WinHttpQueryHeaders(
        request: InternetHandle,
        info_level: u32,
        name: *const u16,
        buffer: *mut std::ffi::c_void,
        size: *mut u32,
        reserved: *mut std::ffi::c_void,
    ) -> i32;
    fn WinHttpQueryDataAvailable(request: InternetHandle, available: *mut u32) -> i32;
    fn WinHttpReadData(
        request: InternetHandle,
        buffer: *mut u8,
        to_read: u32,
        read: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(handle: InternetHandle) -> i32;
}

struct HandleGuard(InternetHandle);
impl Drop for HandleGuard {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

fn parse_url(url: &str) -> Option<(bool, String, u16, String)> {
    let (secure, rest) = match url.strip_prefix("https://") {
        Some(r) => (true, r),
        None => (false, url.strip_prefix("http://")?),
    };
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => {
            (h, p.parse::<u16>().ok()?)
        }
        _ => (hostport, if secure { 443 } else { 80 }),
    };
    if host.is_empty() {
        return None;
    }
    Some((secure, host.to_string(), port, path.to_string()))
}

/// GET sin redirecciones. Devuelve (status, cuerpo) o None ante cualquier
/// fallo (red, TLS, timeout, cuerpo mayor que `max_bytes`).
pub fn get(url: &str, timeout_ms: i32, max_bytes: usize) -> Option<(u16, Vec<u8>)> {
    let (secure, host, port, path) = parse_url(url)?;
    unsafe {
        let agent = wide("MacDock");
        let session = WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session == 0 {
            return None;
        }
        let session = HandleGuard(session);
        let host_w = wide(&host);
        let connect = WinHttpConnect(session.0, host_w.as_ptr(), port, 0);
        if connect == 0 {
            return None;
        }
        let connect = HandleGuard(connect);
        WinHttpSetTimeouts(connect.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let verb = wide("GET");
        let path_w = wide(&path);
        let request = WinHttpOpenRequest(
            connect.0,
            verb.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            if secure { WINHTTP_FLAG_SECURE } else { 0 },
        );
        if request == 0 {
            return None;
        }
        let request = HandleGuard(request);
        WinHttpSetTimeouts(request.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let never = WINHTTP_REDIRECT_POLICY_NEVER;
        let _ = WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &never as *const u32 as *const std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
        if WinHttpSendRequest(request.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 {
            return None;
        }
        if WinHttpReceiveResponse(request.0, std::ptr::null_mut()) == 0 {
            return None;
        }
        let mut status: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status_ok = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut std::ffi::c_void,
            &mut size,
            std::ptr::null_mut(),
        ) != 0;
        let mut body: Vec<u8> = Vec::new();
        loop {
            let mut available: u32 = 0;
            if WinHttpQueryDataAvailable(request.0, &mut available) == 0 {
                return None;
            }
            if available == 0 {
                break;
            }
            if body.len() + available as usize > max_bytes {
                return None;
            }
            let start = body.len();
            body.resize(start + available as usize, 0);
            let mut read: u32 = 0;
            if WinHttpReadData(
                request.0,
                body.as_mut_ptr().add(start),
                available,
                &mut read,
            ) == 0
            {
                return None;
            }
            body.truncate(start + read as usize);
            if read == 0 {
                break;
            }
        }
        Some((if status_ok { status as u16 } else { 0 }, body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_parse() {
        assert_eq!(
            parse_url("https://lrclib.net/api/search?a=1").unwrap(),
            (true, "lrclib.net".into(), 443, "/api/search?a=1".into())
        );
        assert_eq!(parse_url("http://127.0.0.1:9/x").unwrap().2, 9);
        assert!(parse_url("ftp://x").is_none());
    }

    #[test]
    fn unreachable_returns_none() {
        // Puerto cerrado local: debe fallar rápido, sin colgar.
        assert!(get("http://127.0.0.1:9/nada", 700, 1024).is_none());
    }
}
