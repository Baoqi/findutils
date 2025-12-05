use std::fs::File;
use std::io;
use std::path::Path;

#[derive(Debug)]
pub struct Handle {
    file: File,
    dev: u64,
    ino: u64,
}

impl PartialEq for Handle {
    fn eq(&self, other: &Self) -> bool {
        self.dev == other.dev && self.ino == other.ino
    }
}

impl Eq for Handle {}

impl std::hash::Hash for Handle {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.dev.hash(state);
        self.ino.hash(state);
    }
}

// Helper function to get dev and ino from file metadata
fn get_dev_ino(file: &File) -> io::Result<(u64, u64)> {
    use std::os::fd::AsRawFd;
    
    let fd = file.as_raw_fd();
    
    // wasi::fd_filestat_get returns Result<Filestat, Errno>
    let stat = unsafe { wasi::fd_filestat_get(fd as u32) }
        .map_err(|e| io::Error::from_raw_os_error(e.raw() as i32))?;
    
    Ok((stat.dev, stat.ino))
}

impl Handle {
    pub fn from_path<P: AsRef<Path>>(p: P) -> io::Result<Self> {
        let file = File::open(p)?;
        Self::from_file(file)
    }

    pub fn from_file(file: File) -> io::Result<Self> {
        let (dev, ino) = get_dev_ino(&file)?;
        Ok(Handle { file, dev, ino })
    }

    pub fn stdin() -> io::Result<Self> {
        use std::os::fd::FromRawFd;
        // For stdin/stdout/stderr, we can get stats directly without dup
        // since we're only reading metadata
        let stat = unsafe { wasi::fd_filestat_get(0) }
            .map_err(|e| io::Error::from_raw_os_error(e.raw() as i32))?;
        
        // Create a file handle - we use a dummy file since we just need the metadata
        // Actually, we need to be careful here. Let's just store the metadata.
        // For stdin, we don't actually need to hold the file, just the dev/ino
        Ok(Handle {
            file: unsafe { File::from_raw_fd(0) },
            dev: stat.dev,
            ino: stat.ino,
        })
    }

    pub fn stdout() -> io::Result<Self> {
        use std::os::fd::FromRawFd;
        let stat = unsafe { wasi::fd_filestat_get(1) }
            .map_err(|e| io::Error::from_raw_os_error(e.raw() as i32))?;
        
        Ok(Handle {
            file: unsafe { File::from_raw_fd(1) },
            dev: stat.dev,
            ino: stat.ino,
        })
    }

    pub fn stderr() -> io::Result<Self> {
        use std::os::fd::FromRawFd;
        let stat = unsafe { wasi::fd_filestat_get(2) }
            .map_err(|e| io::Error::from_raw_os_error(e.raw() as i32))?;
        
        Ok(Handle {
            file: unsafe { File::from_raw_fd(2) },
            dev: stat.dev,
            ino: stat.ino,
        })
    }

    pub fn as_file(&self) -> &File {
        &self.file
    }

    pub fn as_file_mut(&mut self) -> &mut File {
        &mut self.file
    }

    pub fn dev(&self) -> u64 {
        self.dev
    }

    pub fn ino(&self) -> u64 {
        self.ino
    }
}
