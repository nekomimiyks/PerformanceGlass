use std::{
    ffi::c_void,
    fmt::{self, Write as _},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    mem::size_of_val,
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};
use windows::{
    core::PCWSTR,
    Win32::{
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        },
        UI::Shell::{AttachmentServices, IAttachmentExecute},
    },
};
use windows_sys::Win32::{
    Foundation::HWND,
    Networking::WinHttp::*,
    Security::Cryptography::{
        BCryptGenRandom, BCryptHash, BCRYPT_SHA256_ALG_HANDLE, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    },
    Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, FILE_SHARE_READ},
    UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
};

const RELEASES_PATH: &str = "/nekomimiyks/PerformanceGlass/releases/";
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_INSTALLER_SIZE: usize = 32 * 1024 * 1024;
const REDIRECTS: [u32; 5] = [301, 302, 303, 307, 308];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    pub fn parse(value: &str) -> Option<Self> {
        let mut segments = value.split('.');
        let mut next = || {
            let part = segments.next()?;
            if part.is_empty() || !part.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            part.parse::<u32>().ok()
        };
        let version = Self(next()?, next()?, next()?);
        segments.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

fn release_version(location: &str) -> Option<Version> {
    let path = location
        .strip_prefix("https://github.com")
        .unwrap_or(location);
    let tag = path.strip_prefix(RELEASES_PATH)?.strip_prefix("tag/v")?;
    Version::parse(tag)
}

struct InternetHandle(*mut c_void);

impl InternetHandle {
    fn new(raw: *mut c_void) -> Option<Self> {
        (!raw.is_null()).then(|| Self(raw))
    }
}

impl Drop for InternetHandle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

struct Response {
    request: InternetHandle,
    _connection: InternetHandle,
    _session: InternetHandle,
    status: u32,
}

fn request(host: &str, path: &str, verb: &str) -> io::Result<Response> {
    use crate::ui::wide;
    unsafe {
        let session = InternetHandle::new(WinHttpOpen(
            wide("PerformanceGlass").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))
        .ok_or_else(io::Error::last_os_error)?;
        if WinHttpSetTimeouts(session.0, 4000, 4000, 4000, 4000) == 0 {
            return Err(io::Error::last_os_error());
        }
        let connection =
            InternetHandle::new(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))
                .ok_or_else(io::Error::last_os_error)?;
        let request = InternetHandle::new(WinHttpOpenRequest(
            connection.0,
            wide(verb).as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))
        .ok_or_else(io::Error::last_os_error)?;
        // Handle redirects explicitly so that downloads stay on approved HTTPS hosts.
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        if WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&policy as *const u32).cast(),
            size_of_val(&policy) as u32,
        ) == 0
            || WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return Err(io::Error::last_os_error());
        }

        let mut status = 0u32;
        let mut size = size_of_val(&status) as u32;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut size,
            null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Response {
            request,
            _connection: connection,
            _session: session,
            status,
        })
    }
}

fn redirect(request: &InternetHandle) -> Option<String> {
    unsafe {
        let mut location = [0u16; 4096];
        let mut bytes = size_of_val(&location) as u32;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_LOCATION,
            null(),
            location.as_mut_ptr().cast(),
            &mut bytes,
            null_mut(),
        ) == 0
        {
            return None;
        }
        let end = location.iter().position(|&c| c == 0)?;
        String::from_utf16(&location[..end]).ok()
    }
}

fn latest_release() -> Option<Version> {
    let response = request("github.com", &format!("{RELEASES_PATH}latest"), "HEAD").ok()?;
    if !REDIRECTS.contains(&response.status) {
        return None;
    }
    release_version(&redirect(&response.request)?)
}

fn download(path: &str, max_size: usize) -> Option<Vec<u8>> {
    let start = Instant::now();
    retry_disconnected_download(|| download_once(path, max_size, start))
        .ok()
        .flatten()
}

fn retry_disconnected_download<T>(mut attempt: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for _ in 0..2 {
        match attempt() {
            Err(error) if error.raw_os_error() == Some(ERROR_WINHTTP_CONNECTION_ERROR as i32) => {
                std::thread::sleep(Duration::from_millis(150));
            }
            result => return result,
        }
    }
    attempt()
}

fn download_once(path: &str, max_size: usize, start: Instant) -> io::Result<Option<Vec<u8>>> {
    let mut host = "github.com".to_owned();
    let mut path = path.to_owned();
    for _ in 0..3 {
        let response = request(&host, &path, "GET")?;
        if REDIRECTS.contains(&response.status) {
            let Some(location) = redirect(&response.request) else {
                return Ok(None);
            };
            let Some((next_host, next_path)) = location
                .strip_prefix("https://")
                .and_then(|url| url.split_once('/'))
            else {
                return Ok(None);
            };
            if !matches!(
                next_host,
                "release-assets.githubusercontent.com" | "objects.githubusercontent.com"
            ) {
                return Ok(None);
            }
            host = next_host.to_owned();
            path = format!("/{next_path}");
            continue;
        }
        if response.status != 200 {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 16 * 1024];
        loop {
            let mut read = 0u32;
            if start.elapsed() > Duration::from_secs(120) {
                return Ok(None);
            }
            if unsafe {
                WinHttpReadData(
                    response.request.0,
                    buffer.as_mut_ptr().cast(),
                    buffer.len() as u32,
                    &mut read,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            let read = read as usize;
            if read == 0 {
                return Ok(Some(bytes));
            }
            if bytes.len() + read > max_size {
                return Ok(None);
            }
            bytes.extend_from_slice(&buffer[..read]);
        }
    }
    Ok(None)
}

fn checksum(contents: &[u8], filename: &str) -> Option<[u8; 32]> {
    let contents = std::str::from_utf8(contents)
        .ok()?
        .trim_start_matches('\u{feff}');
    let mut hashes = contents.lines().filter_map(|line| {
        let mut parts = line.split_ascii_whitespace();
        let hex = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name != filename || parts.next().is_some() || hex.len() != 64 || !hex.is_ascii() {
            return None;
        }
        let mut hash = [0u8; 32];
        for (index, byte) in hash.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).ok()?;
        }
        Some(hash)
    });
    let hash = hashes.next()?;
    hashes.next().is_none().then_some(hash)
}

fn sha256(bytes: &[u8]) -> Option<[u8; 32]> {
    let mut hash = [0u8; 32];
    let status = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            bytes.as_ptr(),
            u32::try_from(bytes.len()).ok()?,
            hash.as_mut_ptr(),
            hash.len() as u32,
        )
    };
    (status >= 0).then_some(hash)
}

fn mark_download(path: &[u16], source: &str) -> windows::core::Result<()> {
    let source = crate::ui::wide(source);
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = (|| {
            let attachment: IAttachmentExecute =
                CoCreateInstance(&AttachmentServices, None, CLSCTX_INPROC_SERVER)?;
            attachment.SetLocalPath(PCWSTR(path.as_ptr()))?;
            attachment.SetSource(PCWSTR(source.as_ptr()))?;
            attachment.Save()
        })();
        CoUninitialize();
        result
    }
}

pub struct Installer {
    path: PathBuf,
    lock: Option<File>,
    launched: bool,
}

fn cache_directory() -> PathBuf {
    std::env::temp_dir().join("PerformanceGlass-updates")
}

fn ordinary_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| {
        metadata.is_dir() && metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
    })
}

fn clean_launched_installers(cache: &Path) {
    if !ordinary_directory(cache) {
        return;
    }
    let Ok(entries) = fs::read_dir(cache) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some((version, nonce)) = name.to_str().and_then(|name| name.split_once('_')) else {
            continue;
        };
        let Some(version) = Version::parse(version) else {
            continue;
        };
        if nonce.len() != 32 || !nonce.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            continue;
        }
        let directory = entry.path();
        let marker = directory.join("launched");
        if !ordinary_directory(&directory) || !marker.is_file() {
            continue;
        }
        let setup = directory.join(format!("PerformanceGlass-v{version}-Windows-x64-Setup.exe"));
        // Windows denies deletion while Setup is running. Retry at the next check.
        if let Err(error) = fs::remove_file(setup) {
            if error.kind() != std::io::ErrorKind::NotFound {
                continue;
            }
        }
        let _ = fs::remove_file(marker);
        let _ = fs::remove_dir(directory);
    }
}

impl Installer {
    fn prepare(version: Version) -> Option<Self> {
        let filename = format!("PerformanceGlass-v{version}-Windows-x64-Setup.exe");
        let directory = format!("{RELEASES_PATH}download/v{version}/");
        let asset = format!("{directory}{filename}");
        let expected = checksum(
            &download(&format!("{directory}SHA256SUMS.txt"), 4096)?,
            &filename,
        )?;
        let bytes = download(&asset, MAX_INSTALLER_SIZE)?;
        if sha256(&bytes)? != expected {
            return None;
        }
        let mut random = [0u8; 16];
        if unsafe {
            BCryptGenRandom(
                null_mut(),
                random.as_mut_ptr(),
                random.len() as u32,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        } < 0
        {
            return None;
        }
        let mut name = format!("{version}_");
        for byte in random {
            let _ = write!(name, "{byte:02x}");
        }
        let cache = cache_directory();
        fs::create_dir_all(&cache).ok()?;
        if !ordinary_directory(&cache) {
            return None;
        }
        let temporary = cache.join(name);
        fs::create_dir(&temporary).ok()?;
        let mut installer = Self {
            path: temporary.join(filename),
            lock: None,
            launched: false,
        };
        {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&installer.path)
                .ok()?;
            file.write_all(&bytes).ok()?;
        }
        drop(bytes);
        mark_download(
            &installer.wide_path(),
            &format!("https://github.com{asset}"),
        )
        .ok()?;
        // Keep the verified file open without write or delete sharing through process creation.
        let file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&installer.path)
            .ok()?;
        let mut stored = Vec::new();
        (&file)
            .take(MAX_INSTALLER_SIZE as u64 + 1)
            .read_to_end(&mut stored)
            .ok()?;
        if sha256(&stored)? != expected {
            return None;
        }
        installer.lock = Some(file);
        Some(installer)
    }

    fn wide_path(&self) -> Vec<u16> {
        self.path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    pub unsafe fn launch(&mut self, hwnd: HWND) -> bool {
        let result = ShellExecuteW(
            hwnd,
            crate::ui::wide("open").as_ptr(),
            self.wide_path().as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
        self.launched = result as isize > 32;
        if self.launched {
            if let Some(directory) = self.path.parent() {
                let _ = File::create_new(directory.join("launched"));
            }
        }
        self.launched
    }
}

impl Drop for Installer {
    fn drop(&mut self) {
        self.lock.take();
        if !self.launched {
            let _ = fs::remove_file(&self.path);
            if let Some(parent) = self.path.parent() {
                let _ = fs::remove_dir(parent);
            }
        }
    }
}

#[derive(Default)]
pub struct Check {
    next: Option<Instant>,
    pending: Option<Receiver<Option<Version>>>,
    download: Option<Receiver<Option<Installer>>>,
}

impl Check {
    pub fn start_download(&mut self, version: Version) -> bool {
        if self.download.is_some() || !Self::is_newer(version) {
            return false;
        }
        let (sender, receiver) = mpsc::channel();
        if std::thread::Builder::new()
            .name("update-download".into())
            .spawn(move || {
                let _ = sender.send(Installer::prepare(version));
            })
            .is_err()
        {
            return false;
        }
        self.download = Some(receiver);
        true
    }

    pub fn is_downloading(&self) -> bool {
        self.download.is_some()
    }

    pub fn is_newer(version: Version) -> bool {
        Version::parse(env!("CARGO_PKG_VERSION")).is_some_and(|current| version > current)
    }

    pub fn take_download(&mut self) -> Option<Result<Installer, ()>> {
        let receiver = self.download.as_ref()?;
        let result = match receiver.try_recv() {
            Ok(installer) => installer,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => None,
        };
        self.download = None;
        Some(result.ok_or(()))
    }

    pub fn poll(&mut self, last_notice: Option<Version>) -> Option<Version> {
        if let Some(receiver) = &self.pending {
            let result = match receiver.try_recv() {
                Ok(version) => version,
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => None,
            };
            self.pending = None;
            return result.filter(|&latest| Self::is_newer(latest) && Some(latest) > last_notice);
        }
        let now = Instant::now();
        if self.next.is_none_or(|next| now >= next) {
            self.next = Some(now + CHECK_INTERVAL);
            let (sender, receiver) = mpsc::channel();
            if std::thread::Builder::new()
                .name("update-check".into())
                .spawn(move || {
                    clean_launched_installers(&cache_directory());
                    let _ = sender.send(latest_release());
                })
                .is_ok()
            {
                self.pending = Some(receiver);
            }
        }
        None
    }

    pub fn timer_ms(&self) -> u32 {
        if self.pending.is_some() || self.is_downloading() {
            return 1000;
        }
        self.next
            .map_or(CHECK_INTERVAL, |next| {
                next.saturating_duration_since(Instant::now())
            })
            .as_millis()
            .max(1) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_stable_tags_of_the_official_repository() {
        let canonical = "https://github.com/nekomimiyks/PerformanceGlass/releases/tag/v0.1.20";
        assert_eq!(release_version(canonical), Some(Version(0, 1, 20)));
        assert!(Version::parse("0.2.9") < Version::parse("0.2.10"));
        for invalid in [
            canonical.replace("github.com", "github.com.example.com"),
            canonical.replace("https://", "http://"),
            canonical.replace("/nekomimiyks/", "/someone-else/"),
            format!("{canonical}-preview"),
            format!("{canonical}#page"),
            format!("{canonical}.1"),
        ] {
            assert_eq!(release_version(&invalid), None, "{invalid}");
        }
    }

    #[test]
    fn checksum_must_identify_the_exact_installer() {
        let hash = "0123456789abcdef".repeat(4);
        let entry = format!("{hash}  Setup.exe\r\n");
        assert_eq!(
            checksum(entry.as_bytes(), "Setup.exe"),
            Some(
                [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]
                    .repeat(4)
                    .try_into()
                    .unwrap()
            )
        );
        assert_eq!(checksum(entry.as_bytes(), "Elsewhere.exe"), None);
        let duplicate = format!("{entry}{entry}");
        assert_eq!(checksum(duplicate.as_bytes(), "Setup.exe"), None);
        let invalid = format!("{}  Setup.exe", "x".repeat(64));
        assert_eq!(checksum(invalid.as_bytes(), "Setup.exe"), None);
    }

    #[test]
    fn only_disconnected_downloads_retry_with_a_limit() {
        let disconnected = || io::Error::from_raw_os_error(ERROR_WINHTTP_CONNECTION_ERROR as i32);
        let mut responses = [Err(disconnected()), Ok(Some(7))].into_iter();
        assert_eq!(
            retry_disconnected_download(|| responses.next().unwrap()).unwrap(),
            Some(7)
        );
        let mut attempts = 0;
        assert!(retry_disconnected_download::<()>(|| {
            attempts += 1;
            Err(disconnected())
        })
        .is_err());
        assert_eq!(attempts, 3);
        let mut responses = [Ok(None::<u8>)].into_iter();
        assert_eq!(
            retry_disconnected_download(|| responses.next().unwrap()).unwrap(),
            None
        );
        let mut responses = [Err::<(), _>(io::Error::from_raw_os_error(5))].into_iter();
        assert_eq!(
            retry_disconnected_download(|| responses.next().unwrap())
                .unwrap_err()
                .raw_os_error(),
            Some(5)
        );
    }

    #[test]
    fn cleanup_waits_for_launched_setup_and_keeps_other_files() {
        let cache = std::env::temp_dir().join(format!(
            "PerformanceGlass-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let directory = cache.join("1.2.3_123456789abcdef0123456789abcdef0");
        fs::create_dir_all(&directory).unwrap();
        let setup = directory.join("PerformanceGlass-v1.2.3-Windows-x64-Setup.exe");
        let other = directory.join("other.txt");
        fs::write(&setup, b"setup").unwrap();
        fs::write(&other, b"other").unwrap();
        clean_launched_installers(&cache);
        assert!(setup.exists());
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&setup)
            .unwrap();
        fs::write(directory.join("launched"), b"").unwrap();
        clean_launched_installers(&cache);
        assert!(setup.exists());
        drop(lock);
        clean_launched_installers(&cache);
        assert!(!setup.exists());
        assert_eq!(fs::read(&other).unwrap(), b"other");
        fs::remove_file(other).unwrap();
        fs::remove_dir(directory).unwrap();
        fs::remove_dir(cache).unwrap();
    }

    #[test]
    #[ignore = "requires an internet connection to GitHub"]
    fn published_github_installer_can_be_verified_and_prepared() {
        let version = latest_release().expect("GitHub latest release redirect");
        let installer =
            Installer::prepare(version).expect("download and validate published installer");
        assert!(installer.path.is_file());
        let path = installer.path.clone();
        drop(installer);
        assert!(!path.exists());
    }
}
