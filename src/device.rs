use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct DiscoveredPort {
    pub class_entry: String,
    pub device_path: PathBuf,
}

pub fn discover_port(
    sysfs_root: &Path,
    dev_root: &Path,
    expected_name: &str,
) -> io::Result<Option<DiscoveredPort>> {
    let entries = match fs::read_dir(sysfs_root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };

    let mut entries = entries.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let class_entry = entry.file_name().to_string_lossy().into_owned();
        let name = match fs::read_to_string(entry.path().join("name")) {
            Ok(name) => name.trim().to_owned(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if name != expected_name {
            continue;
        }

        let device_path = dev_root.join(&class_entry);
        let metadata = match fs::metadata(&device_path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if !metadata.file_type().is_char_device() {
            continue;
        }

        return Ok(Some(DiscoveredPort { class_entry, device_path }));
    }
    Ok(None)
}

pub struct Port {
    file: File,
}

impl Port {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)?;
        Ok(Self { file })
    }

    pub fn read_available(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        let events = self.poll(libc::POLLIN, timeout)?;
        if events & libc::POLLIN != 0 {
            let mut buffer = vec![0_u8; 16 * 1024];
            match self.file.read(&mut buffer) {
                Ok(0) => return Err(disconnected_error()),
                Ok(count) => {
                    buffer.truncate(count);
                    return Ok(Some(buffer));
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(None),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => return Ok(None),
                Err(error) if error.raw_os_error() == Some(libc::EIO) => {
                    return Err(disconnected_error())
                }
                Err(error) => return Err(error),
            }
        }
        if is_hangup(events) {
            return Err(disconnected_error());
        }
        Ok(None)
    }

    pub fn is_disconnected(&self) -> io::Result<bool> {
        Ok(is_hangup(self.poll(0, Duration::ZERO)?))
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut offset = 0;
        while offset < bytes.len() {
            let events = self.poll(libc::POLLOUT, Duration::from_millis(250))?;
            if is_hangup(events) {
                return Err(disconnected_error());
            }
            if events & libc::POLLOUT == 0 {
                continue;
            }
            match self.file.write(&bytes[offset..]) {
                Ok(0) => return Err(disconnected_error()),
                Ok(count) => offset += count,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.raw_os_error() == Some(libc::EIO) => {
                    return Err(disconnected_error())
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn poll(&self, requested: i16, timeout: Duration) -> io::Result<i16> {
        let mut descriptor = libc::pollfd {
            fd: self.file.as_raw_fd(),
            events: requested,
            revents: 0,
        };
        let milliseconds = timeout.as_millis().min(i32::MAX as u128) as i32;
        let result = unsafe { libc::poll(&mut descriptor, 1, milliseconds) };
        if result < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                return Ok(0);
            }
            return Err(error);
        }
        Ok(descriptor.revents)
    }
}

fn is_hangup(events: i16) -> bool {
    events & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

fn disconnected_error() -> io::Error {
    io::Error::new(io::ErrorKind::NotConnected, "virtio-serial device disconnected")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn finds_port_by_name_not_device_number() {
        let root = std::env::temp_dir().join(format!(
            "virtio-discovery-{}-{}",
            std::process::id(),
            crate::audit::timestamp_ms()
        ));
        let sysfs = root.join("sysfs");
        let dev = root.join("dev");
        fs::create_dir_all(sysfs.join("vport7p1")).unwrap();
        fs::create_dir_all(&dev).unwrap();
        fs::write(sysfs.join("vport7p1/name"), "org.alpine.agent.exec.0\n").unwrap();
        symlink("/dev/null", dev.join("vport7p1")).unwrap();

        let found = discover_port(&sysfs, &dev, "org.alpine.agent.exec.0")
            .unwrap().unwrap();
        assert_eq!(found.class_entry, "vport7p1");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ignores_non_character_device_nodes() {
        let root = std::env::temp_dir().join(format!(
            "virtio-discovery-{}-{}",
            std::process::id(),
            crate::audit::timestamp_ms()
        ));
        let sysfs = root.join("sysfs");
        let dev = root.join("dev");
        fs::create_dir_all(sysfs.join("vport2p1")).unwrap();
        fs::create_dir_all(&dev).unwrap();
        fs::write(sysfs.join("vport2p1/name"), "expected\n").unwrap();
        fs::write(dev.join("vport2p1"), "not a char device").unwrap();

        assert!(discover_port(&sysfs, &dev, "expected").unwrap().is_none());
        fs::remove_dir_all(root).unwrap();
    }
}
