use std::fs::File;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, RawHandle};
use std::path::Path;

use winapi_util as winutil;

// For correctness, it is critical that both file handles remain open while
// their attributes are checked for equality. In particular, the file index
// numbers on a Windows stat object are not guaranteed to remain stable over
// time.
//
// See the docs and remarks on MSDN:
// https://msdn.microsoft.com/en-us/library/windows/desktop/aa363788(v=vs.85).aspx
//
// It gets worse. It appears that the index numbers are not always
// guaranteed to be unique. Namely, ReFS uses 128 bit numbers for unique
// identifiers. This requires a distinct syscall to get `FILE_ID_INFO`
// documented here:
// https://msdn.microsoft.com/en-us/library/windows/desktop/hh802691(v=vs.85).aspx
//
// It seems straight-forward enough to modify this code to use
// `FILE_ID_INFO` when available (minimum Windows Server 2012), but I don't
// have access to such Windows machines.
//
// Two notes.
//
// 1. Java's NIO uses the approach implemented here and appears to ignore
//    `FILE_ID_INFO` altogether. So Java's NIO and this code are
//    susceptible to bugs when running on a file system where
//    `IsVolumeSerialNumber` and `nFileIndex{High,Low}` are not unique.
//
// 2. LLVM has a bug where they fetch the id of a file and continue to use
//    it even after the handle has been closed, so that uniqueness is no
//    longer guaranteed (when `IsVolumeSerialNumber` and
//    `nFileIndex{High,Low}` are unique).
//    bug: http://lists.llvm.org/pipermail/llvm-bugs/2014-December/037218.html
//    bug: https://bugs.chromium.org/p/chromium/issues/detail?id=487827
//    fix: https://reviews.llvm.org/D37215

#[derive(Debug, Eq, PartialEq, Hash)]
pub struct Handle {
    file: File,
    key: Option<winutil::file::Information>,
}

impl Handle {
    pub fn from_path<P: AsRef<Path>>(p: P) -> io::Result<Handle> {
        let file = File::open(p)?;
        Handle::from_file(file)
    }

    pub fn from_file(file: File) -> io::Result<Handle> {
        let key = winutil::file::information(&file).ok();
        Ok(Handle { file, key })
    }

    pub fn stdin() -> io::Result<Handle> {
        Handle::from_file(unsafe {
            File::from_raw_handle(winutil::HandleRef::stdin().as_raw_handle())
        })
    }

    pub fn stdout() -> io::Result<Handle> {
        Handle::from_file(unsafe {
            File::from_raw_handle(winutil::HandleRef::stdout().as_raw_handle())
        })
    }

    pub fn stderr() -> io::Result<Handle> {
        Handle::from_file(unsafe {
            File::from_raw_handle(winutil::HandleRef::stderr().as_raw_handle())
        })
    }

    pub fn as_file(&self) -> &File {
        &self.file
    }

    pub fn as_file_mut(&mut self) -> &mut File {
        &mut self.file
    }
}

