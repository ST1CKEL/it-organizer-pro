//! Fetch the pinned Windows package without tying download time to bandwidth.
//! The Shell dialog stays on the calling thread. Only the worker owns WinHTTP.
use super::{SHA256, SIZE};
use sha2::{Digest, Sha256};
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Networking::WinHttp::*,
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize,
        },
        UI::Shell::{CLSID_ProgressDialog, IProgressDialog, PROGDLG_NOTIME},
    },
    core::{HSTRING, PCWSTR, w},
};

const NETWORK: &str = "Das Update konnte nicht sicher von KICO geladen werden.";
const INVALID: &str = "Das KICO-Paket ist unvollständig oder seine Prüfsumme stimmt nicht.";
const CANCELLED: &str = "Download abgebrochen.";
const STALLED: &str = "Seit 90 Sekunden wurden keine Daten von KICO empfangen.";
const UI: &str = "Die Fortschrittsanzeige für das Update konnte nicht geöffnet werden.";
const IDLE: Duration = Duration::from_secs(90);

#[derive(Default)]
struct Transfer {
    received: AtomicUsize,
    cancelled: AtomicBool,
}

struct Internet(*mut c_void);
impl Internet {
    fn open(handle: *mut c_void) -> Result<Self, &'static str> {
        if handle.is_null() {
            Err(NETWORK)
        } else {
            Ok(Self(handle))
        }
    }
}

impl Drop for Internet {
    fn drop(&mut self) {
        // SAFETY: Each handle has one owner and all calls are synchronous.
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

fn download(state: &Transfer) -> Result<Vec<u8>, &'static str> {
    // SAFETY: The strings live for the complete request. Each native output
    // points at a writable buffer with the exact capacity passed to WinHTTP.
    unsafe {
        let session = Internet::open(WinHttpOpen(
            w!("IT-Organizer Pro/1.1.4"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 15_000, 30_000, 30_000, 90_000).map_err(|_| NETWORK)?;
        let host = Internet::open(WinHttpConnect(
            session.0,
            w!("download.kico-dev.de"),
            443,
            0,
        ))?;
        let request = Internet::open(WinHttpOpenRequest(
            host.0,
            w!("GET"),
            w!("/it-organizer-pro/1.1.4/payload/IT-Organizer-Pro-1.1.4-windows-x86_64.zip"),
            PCWSTR::null(),
            PCWSTR::null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        // Keep Windows TLS validation and the system proxy. This public URL
        // needs no cookies, credentials, or redirects to another endpoint.
        let disabled =
            WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS;
        WinHttpSetOption(
            Some(request.0),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(&disabled.to_ne_bytes()),
        )
        .map_err(|_| NETWORK)?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|_| NETWORK)?;
        WinHttpReceiveResponse(request.0, null_mut()).map_err(|_| NETWORK)?;
        let mut status = 0u32;
        let mut len = size_of_val(&status) as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut len,
            null_mut(),
        )
        .map_err(|_| NETWORK)?;
        if status != 200 {
            return Err(NETWORK);
        }

        let mut data = Vec::with_capacity(SIZE);
        let mut buffer = [0u8; 65536];
        loop {
            if state.cancelled.load(Relaxed) {
                return Err(CANCELLED);
            }
            // Read available bytes promptly even at very low transfer rates.
            // A zero-byte read is the definitive end of the response.
            let mut available = 0;
            WinHttpQueryDataAvailable(request.0, &mut available).map_err(|_| NETWORK)?;
            let mut count = 0;
            WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                available.clamp(1, buffer.len() as u32),
                &mut count,
            )
            .map_err(|_| NETWORK)?;
            if count == 0 {
                break;
            }
            if count as usize > SIZE - data.len() {
                return Err(INVALID);
            }
            data.extend_from_slice(&buffer[..count as usize]);
            state.received.store(data.len(), Relaxed);
        }
        if data.len() != SIZE || format!("{:x}", Sha256::digest(&data)) != SHA256 {
            return Err(INVALID);
        }
        Ok(data)
    }
}

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: Created only after successful CoInitializeEx on this thread.
        unsafe { CoUninitialize() }
    }
}

struct Dialog(IProgressDialog);
impl Drop for Dialog {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.StopProgressDialog();
        }
    }
}

impl Dialog {
    fn open() -> windows::core::Result<Self> {
        // SAFETY: Shell owns the native window. All COM calls and the final
        // release happen in the same initialized apartment.
        unsafe {
            let dialog: IProgressDialog =
                CoCreateInstance(&CLSID_ProgressDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetTitle(w!("IT-Organizer Pro – Update auf 1.1.4"))?;
            dialog.SetLine(1, w!("Das Update wird von KICO geladen."), false, None)?;
            dialog.SetLine(
                3,
                w!("Nach Abbruch 1.1.3 schließen und App wie gewohnt öffnen."),
                false,
                None,
            )?;
            dialog.SetCancelMsg(w!("Download wird beendet …"), None)?;
            dialog.StartProgressDialog(None, None, PROGDLG_NOTIME, None)?;
            Ok(Self(dialog))
        }
    }

    fn show(&self, bytes: usize) -> windows::core::Result<()> {
        let text =
            format!("{:.2} von {:.2} MB", bytes as f64 / 1e6, SIZE as f64 / 1e6).replace('.', ",");
        unsafe {
            self.0.SetProgress64(bytes as u64, SIZE as u64)?;
            self.0.SetLine(2, &HSTRING::from(text), false, None)?;
            if bytes == SIZE {
                self.0
                    .SetLine(1, w!("Das Update wird geprüft."), false, None)?;
            }
        }
        Ok(())
    }
}

pub(super) fn receive() -> Result<Vec<u8>, String> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok() }.map_err(|_| UI)?;
    let _apartment = Apartment;
    let dialog = Dialog::open().map_err(|_| UI)?;
    dialog.show(0).map_err(|_| UI)?;
    let transfer = Arc::<Transfer>::default();
    let worker = transfer.clone();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(download(&worker));
    });

    let mut previous = 0;
    let mut last_data = Instant::now();
    let result = loop {
        let message = receiver.recv_timeout(Duration::from_millis(100));
        if unsafe { dialog.0.HasUserCancelled() }.as_bool() {
            break Err(CANCELLED);
        }
        let current = transfer.received.load(Relaxed);
        if current != previous {
            last_data = Instant::now();
            previous = current;
            if dialog.show(current).is_err() {
                break Err(UI);
            }
        } else if last_data.elapsed() >= IDLE {
            break Err(STALLED);
        }
        match message {
            Ok(result) => break result,
            Err(mpsc::RecvTimeoutError::Disconnected) => break Err(NETWORK),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    };
    // Do not wait on a blocked network request after the user cancels. The
    // worker holds no file handles and can neither install nor launch anything.
    transfer.cancelled.store(true, Relaxed);
    result.map_err(String::from)
}
