//! Brings one file, going on from where it was if the server allows it.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Condvar, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use gummi_core::{Content, WebAddress};
use gummi_storage::fingerprint;
use ureq::http::{HeaderMap, StatusCode};

use crate::web::{Web, WebError, header};

const BUFFER_BYTES: usize = 256 * 1024;
/// How long it can take to notice that it has to stop.
const GLANCE: Duration = Duration::from_millis(100);
/// More than any mod, and it stops a server that never ends.
const MAX_BYTES: u64 = 64 * 1024 * 1024 * 1024;
/// Left free, because the disk is often the one of the system.
const SPACE_MARGIN: u64 = 256 * 1024 * 1024;
/// A power cut can lose what Windows had not written yet, so it is told to every so often.
const SYNC_BYTES: u64 = 32 * 1024 * 1024;
/// How much of the end of a file may have been lost that way.
pub const UNSURE_BYTES: u64 = 2 * SYNC_BYTES;
/// In a row and without having received much between them.
const MAX_FAILURES: u32 = 5;
const MUCH: u64 = 1024 * 1024;
/// If the server asks for more than this, it is better to let the person decide.
const MAX_WAIT: Duration = Duration::from_secs(60);

#[derive(Debug, thiserror::Error)]
pub enum TransferError {
    #[error(transparent)]
    Web(#[from] WebError),
    #[error("it is not the file that was published: {0}")]
    Altered(String),
    #[error("the server sent a web page")]
    NotAFile,
    #[error("{required} bytes are needed and {available} are free")]
    NoSpace { required: u64, available: u64 },
    #[error("{0}")]
    Disk(io::Error),
    #[error("it was stopped")]
    Stopped,
}

/// What is known of the file before asking for it.
#[derive(Debug, Clone, Copy)]
pub struct Expected {
    pub size: Option<u64>,
    pub sha256: Option<[u8; 32]>,
}

/// Lets others see how a transfer goes and stop it.
#[derive(Default)]
pub struct Control {
    stopped: Mutex<bool>,
    changed: Condvar,
    received: AtomicU64,
    /// 0 while it is not known.
    total: AtomicU64,
    checking: AtomicBool,
}

impl Control {
    /// Takes effect at once, even if the server is silent.
    pub fn stop(&self) {
        *self.stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.changed.notify_all();
    }

    pub fn received(&self) -> u64 {
        self.received.load(Ordering::Relaxed)
    }

    pub fn total(&self) -> Option<u64> {
        Some(self.total.load(Ordering::Relaxed)).filter(|total| *total > 0)
    }

    pub fn is_checking(&self) -> bool {
        self.checking.load(Ordering::Relaxed)
    }

    pub fn is_stopped(&self) -> bool {
        *self.stopped.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stops waiting as soon as it is told to, whatever the server does.
    fn next(&self, pieces: &Receiver<Received>) -> Result<Piece, TransferError> {
        loop {
            if self.is_stopped() {
                return Err(TransferError::Stopped);
            }
            match pieces.recv_timeout(GLANCE) {
                Ok(piece) => return Ok(piece?),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(WebError::Offline("the connection was lost".into()).into());
                }
            }
        }
    }

    fn wait(&self, time: Duration) {
        let stopped = self.stopped.lock().unwrap_or_else(PoisonError::into_inner);
        drop(
            self.changed
                .wait_timeout_while(stopped, time, |stopped| !*stopped),
        );
    }
}

/// Leaves the complete and checked file in `part`. If it fails, what was received stays there
/// unless it cannot serve. `remember` saves what the server calls this content, to be able to
/// go on another day.
pub fn transfer(
    web: &Web,
    address: &WebAddress,
    part: &Path,
    validator: Option<String>,
    expected: Expected,
    control: &Control,
    remember: &mut dyn FnMut(Option<&str>),
) -> Result<Content, TransferError> {
    let mut job = Job {
        web,
        address,
        part,
        validator,
        expected,
        control,
        remember,
    };
    let mut failures = 0;
    let mut restarted = false;
    // What is received again after starting over is not progress.
    let mut furthest = job.kept()?;
    loop {
        let resumed = job.kept()? > 0;
        let result = job.attempt();
        if control.is_stopped() {
            return Err(TransferError::Stopped);
        }
        let error = match result.and_then(|()| job.check()) {
            Ok(content) => return Ok(content),
            // What was there may be from another version of the file.
            Err(TransferError::Altered(_)) if resumed && !restarted => {
                restarted = true;
                job.restart()?;
                continue;
            }
            Err(error) => error,
        };
        if matches!(error, TransferError::Altered(_)) {
            job.restart()?;
        }
        let wait = match &error {
            TransferError::Web(WebError::Limited { seconds }) => {
                Duration::from_secs(seconds.unwrap_or(MAX_WAIT.as_secs() + 1))
            }
            TransferError::Web(WebError::Offline(_) | WebError::TimedOut)
            | TransferError::Web(WebError::Status(408 | 500 | 502 | 503 | 504)) => {
                Duration::from_secs(1 << failures)
            }
            _ => return Err(error),
        };
        failures = if control.received() >= furthest + MUCH {
            furthest = control.received();
            1
        } else {
            failures + 1
        };
        if failures >= MAX_FAILURES || wait > MAX_WAIT {
            return Err(error);
        }
        control.wait(wait);
    }
}

struct Job<'a> {
    web: &'a Web,
    address: &'a WebAddress,
    part: &'a Path,
    validator: Option<String>,
    expected: Expected,
    control: &'a Control,
    remember: &'a mut dyn FnMut(Option<&str>),
}

impl Job<'_> {
    /// How much of the file is on disk and can be trusted to go on from there: the server has
    /// to be able to say that it has not changed, or there has to be a hash to find out.
    fn kept(&self) -> Result<u64, TransferError> {
        let size = match fs::metadata(self.part) {
            Ok(metadata) => metadata.len(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
            Err(error) => return Err(TransferError::Disk(error)),
        };
        let checkable = self.validator.is_some() || self.expected.sha256.is_some();
        let possible = self.expected.size.is_none_or(|expected| size <= expected);
        Ok(if checkable && possible { size } else { 0 })
    }

    fn restart(&mut self) -> Result<(), TransferError> {
        self.validator = None;
        (self.remember)(None);
        self.control.received.store(0, Ordering::Relaxed);
        match fs::remove_file(self.part) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(TransferError::Disk(error))
            }
            _ => Ok(()),
        }
    }

    fn attempt(&mut self) -> Result<(), TransferError> {
        let kept = self.kept()?;
        self.control.received.store(kept, Ordering::Relaxed);
        self.control
            .total
            .store(self.expected.size.unwrap_or(0), Ordering::Relaxed);
        if kept > 0 && self.expected.size == Some(kept) {
            return Ok(());
        }
        let pieces = ask(self.web, self.address, kept, self.validator.clone());
        let Piece::Head(status, headers) = self.control.next(&pieces)? else {
            return Err(WebError::Offline("it did not begin".into()).into());
        };
        let headers = &headers;
        let number = |name| header(headers, name).and_then(|text| text.trim().parse::<u64>().ok());
        // A weak one can name two different contents.
        let strong = header(headers, "etag").filter(|etag| !etag.starts_with("W/"));
        let fresh = strong.map(str::to_owned);
        // The server of GitHub goes on without looking at what it was asked to compare.
        let is_another = self.validator.is_some() && fresh.is_some() && fresh != self.validator;
        if status == StatusCode::PARTIAL_CONTENT && is_another {
            self.restart()?;
            return Err(WebError::Offline("the file is another now".into()).into());
        }
        let (start, total) = match status {
            StatusCode::PARTIAL_CONTENT => {
                let range = header(headers, "content-range").and_then(parse_range);
                match range {
                    Some((start, total)) if start == kept => (start, total),
                    _ => {
                        self.restart()?;
                        return Err(WebError::Offline("the server sent another part".into()).into());
                    }
                }
            }
            StatusCode::RANGE_NOT_SATISFIABLE => {
                let range = header(headers, "content-range").unwrap_or("");
                let whole = range
                    .strip_prefix("bytes */")
                    .and_then(|n| n.trim().parse().ok());
                if whole == Some(kept) && kept > 0 {
                    return Ok(());
                }
                self.restart()?;
                return Err(WebError::Offline("the server sent another part".into()).into());
            }
            _ => (0, number("content-length")),
        };
        if header(headers, "content-type").is_some_and(|kind| kind.starts_with("text/html")) {
            return Err(TransferError::NotAFile);
        }
        if header(headers, "content-encoding").is_some_and(|kind| kind != "identity") {
            return Err(WebError::Unexpected("it is compressed again".into()).into());
        }
        if let (Some(total), Some(expected)) = (total, self.expected.size)
            && total != expected
        {
            return Err(TransferError::Altered(format!(
                "{total} bytes, not {expected}"
            )));
        }
        let limit = self.expected.size.or(total).unwrap_or(MAX_BYTES);
        if limit > MAX_BYTES {
            return Err(WebError::TooLarge.into());
        }
        self.control.received.store(start, Ordering::Relaxed);
        if let Some(total) = total.or(self.expected.size) {
            self.control.total.store(total, Ordering::Relaxed);
            require_space(self.part, total.saturating_sub(start))?;
        }
        let mut file = open(self.part, start).map_err(TransferError::Disk)?;
        // Not before: until here the part could be from another content.
        if start == 0 && fresh != self.validator {
            self.validator = fresh;
            (self.remember)(self.validator.as_deref());
        }
        let received = receive(&pieces, &mut file, self.part, limit, self.control);
        // Also after a failure: what is kept has to be on disk.
        file.sync_all().map_err(TransferError::Disk)?;
        received?;
        let size = self.control.received();
        match total.or(self.expected.size) {
            Some(total) if size < total => {
                Err(WebError::Offline(format!("it ended after {size} of {total} bytes")).into())
            }
            _ => Ok(()),
        }
    }

    fn check(&self) -> Result<Content, TransferError> {
        self.control.checking.store(true, Ordering::Relaxed);
        let content = fingerprint(self.part).map_err(TransferError::Disk);
        self.control.checking.store(false, Ordering::Relaxed);
        let content = content?;
        if self.expected.size.is_some_and(|size| size != content.size) {
            return Err(TransferError::Altered(format!("{} bytes", content.size)));
        }
        if self
            .expected
            .sha256
            .is_some_and(|hash| hash != content.sha256)
        {
            return Err(TransferError::Altered("its SHA-256 is another".into()));
        }
        Ok(content)
    }
}

fn open(part: &Path, start: u64) -> io::Result<File> {
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(part)?;
    file.set_len(start)?;
    file.seek(SeekFrom::Start(start))?;
    Ok(file)
}

fn receive(
    pieces: &Receiver<Received>,
    file: &mut File,
    part: &Path,
    limit: u64,
    control: &Control,
) -> Result<(), TransferError> {
    let mut unsynced = 0;
    loop {
        let Piece::Bytes(bytes) = control.next(pieces)? else {
            return Ok(());
        };
        let size = bytes.len() as u64;
        if control.received() + size > limit {
            return Err(TransferError::Altered("it is longer than it said".into()));
        }
        file.write_all(&bytes).map_err(TransferError::Disk)?;
        control.received.fetch_add(size, Ordering::Relaxed);
        unsynced += size;
        if unsynced >= SYNC_BYTES {
            unsynced = 0;
            file.sync_data().map_err(TransferError::Disk)?;
            // Other downloads and programs use the same disk.
            require_space(part, 0)?;
        }
    }
}

enum Piece {
    Head(StatusCode, HeaderMap),
    Bytes(Vec<u8>),
    End,
}

type Received = Result<Piece, WebError>;

/// Asks for the file in another thread. Windows does not let a connection that waits for a
/// silent server be interrupted, so whoever stops leaves it, and it ends alone when its time
/// is over.
fn ask(
    web: &Web,
    address: &WebAddress,
    start: u64,
    validator: Option<String>,
) -> Receiver<Received> {
    let (sender, receiver) = mpsc::sync_channel(2);
    let (web, address) = (web.clone(), address.clone());
    thread::spawn(move || {
        let end = send(&web, &address, start, validator.as_deref(), &sender);
        // If nobody is listening, nobody needs it.
        let _ = sender.send(end.map(|()| Piece::End));
    });
    receiver
}

fn send(
    web: &Web,
    address: &WebAddress,
    start: u64,
    validator: Option<&str>,
    to: &SyncSender<Received>,
) -> Result<(), WebError> {
    let mut response = web.file(address, start, validator)?;
    let head = Piece::Head(response.status(), response.headers().clone());
    let mut listened = to.send(Ok(head)).is_ok();
    let mut body = response.body_mut().as_reader();
    let mut buffer = vec![0; BUFFER_BYTES];
    while listened {
        let read = match body.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
        };
        let bytes = buffer.get(..read).unwrap_or_default().to_vec();
        listened = to.send(Ok(Piece::Bytes(bytes))).is_ok();
    }
    Ok(())
}

/// "bytes 5-9/10" is the start and, if it says so, the size of the whole file.
fn parse_range(text: &str) -> Option<(u64, Option<u64>)> {
    let (range, total) = text.trim().strip_prefix("bytes ")?.split_once('/')?;
    let (start, _) = range.split_once('-')?;
    Some((start.trim().parse().ok()?, total.trim().parse().ok()))
}

fn require_space(part: &Path, bytes: u64) -> Result<(), TransferError> {
    let folder = part.parent().unwrap_or(part);
    let available = fs4::available_space(folder).map_err(TransferError::Disk)?;
    let required = bytes.saturating_add(SPACE_MARGIN);
    if available < required {
        return Err(TransferError::NoSpace {
            required,
            available,
        });
    }
    Ok(())
}
