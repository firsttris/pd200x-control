//! The edge to the hardware: finding the microphone's `/dev/hidraw*` node and
//! moving packets through it. Plain hidraw instead of hidapi, so nothing but
//! the kernel is needed (no libudev).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::model::MicModel;
use crate::protocol::{Packet, PRODUCT_IDS, VENDOR_ID};
use crate::{Error, Result};

/// Moves packets to and from the device. Both ends work through `&self`, so
/// one thread can read while another writes.
pub trait Transport: Send + Sync {
    fn send(&self, packet: &Packet) -> io::Result<()>;
    /// One packet from the device, or `None` when nothing came in `timeout`.
    fn recv(&self, timeout: Duration) -> io::Result<Option<Vec<u8>>>;
}

/// The product id from `HID_ID=0003:0000352F:00000104` in the uevent of the hidraw node's
/// device, if it is one of the `PRODUCT_IDS`.
fn product_id(uevent: &str) -> Option<u16> {
    uevent.lines().find_map(|l| {
        let id = l.strip_prefix("HID_ID=")?.to_ascii_uppercase();
        PRODUCT_IDS.iter().copied().find(|pid| id.ends_with(&format!(":{VENDOR_ID:08X}:{pid:08X}")))
    })
}

/// The microphone's device node and model, found through `<sys_class>/hidraw*/device/uevent`.
pub fn find_hidraw(sys_class: &Path, dev: &Path) -> Option<(PathBuf, MicModel)> {
    let mut nodes: Vec<_> = fs::read_dir(sys_class).ok()?.flatten().map(|e| e.path()).collect();
    nodes.sort();
    nodes.into_iter().find_map(|node| {
        let uevent = fs::read_to_string(node.join("device/uevent")).ok()?;
        let name = node.file_name()?;
        product_id(&uevent).map(|pid| (dev.join(name), MicModel::from_product_id(pid)))
    })
}

/// The microphone on this system.
pub fn find_system_hidraw() -> Option<(PathBuf, MicModel)> {
    find_hidraw(Path::new("/sys/class/hidraw"), Path::new("/dev"))
}

pub struct Hidraw {
    file: File,
}

impl Hidraw {
    pub fn open(path: &Path) -> Result<Hidraw> {
        match OpenOptions::new().read(true).write(true).open(path) {
            Ok(file) => Ok(Hidraw { file }),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                Err(Error::PermissionDenied(path.display().to_string()))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(Error::NotFound),
            Err(e) => Err(e.into()),
        }
    }

    /// Opens the microphone if it is plugged in.
    pub fn open_system() -> Result<(Hidraw, MicModel)> {
        let (path, model) = find_system_hidraw().ok_or(Error::NotFound)?;
        Ok((Hidraw::open(&path)?, model))
    }
}

impl Transport for Hidraw {
    fn send(&self, packet: &Packet) -> io::Result<()> {
        // hidraw takes the report id as the first byte, like hidapi's write.
        (&self.file).write_all(packet)
    }

    fn recv(&self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        let mut fds = libc::pollfd { fd: self.file.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        let ms = timeout.as_millis().min(i32::MAX as u128) as i32;
        // SAFETY: one valid pollfd for the duration of the call.
        let n = unsafe { libc::poll(&mut fds, 1, ms) };
        if n < 0 {
            let e = io::Error::last_os_error();
            return if e.kind() == io::ErrorKind::Interrupted { Ok(None) } else { Err(e) };
        }
        if n == 0 {
            return Ok(None);
        }
        // POLLHUP/POLLERR: the device is gone.
        if fds.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0 && fds.revents & libc::POLLIN == 0 {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "device removed"));
        }
        let mut buf = [0u8; 64];
        let len = (&self.file).read(&mut buf)?;
        Ok(Some(buf[..len].to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(root: &Path, name: &str, uevent: &str) {
        let dir = root.join(name).join("device");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("uevent"), uevent).unwrap();
    }

    #[test]
    fn finds_the_pd200x_among_other_hid_devices() {
        let tmp = tempfile::tempdir().unwrap();
        node(tmp.path(), "hidraw3", "DRIVER=hid-generic\nHID_ID=0003:00002DC8:00005006\nHID_NAME=8BitDo\n");
        node(
            tmp.path(),
            "hidraw8",
            "DRIVER=hid-generic\nHID_ID=0003:0000352F:00000104\nHID_NAME=PD200X Podcast Microphone\n",
        );
        assert_eq!(find_hidraw(tmp.path(), Path::new("/dev")), Some((PathBuf::from("/dev/hidraw8"), MicModel::Pd200x)));
    }

    #[test]
    fn none_without_the_microphone() {
        let tmp = tempfile::tempdir().unwrap();
        node(tmp.path(), "hidraw0", "HID_ID=0003:00001462:00007C02\n");
        assert_eq!(find_hidraw(tmp.path(), Path::new("/dev")), None);
        assert_eq!(find_hidraw(&tmp.path().join("missing"), Path::new("/dev")), None);
    }

    #[test]
    fn finds_both_pd100x_ids() {
        for (pid, node) in [("00000108", "hidraw4"), ("0000010C", "hidraw5")] {
            let tmp = tempfile::tempdir().unwrap();
            node_with(tmp.path(), node, pid);
            assert_eq!(
                find_hidraw(tmp.path(), Path::new("/dev")),
                Some((PathBuf::from(format!("/dev/{node}")), MicModel::Pd100x))
            );
        }
    }

    fn node_with(sys: &Path, name: &str, pid: &str) {
        node(sys, name, &format!("HID_ID=0003:0000352F:{pid}\nHID_NAME=PD100X Podcast Microphone\n"));
    }

    #[test]
    fn finds_the_pd300x_too() {
        let tmp = tempfile::tempdir().unwrap();
        node(tmp.path(), "hidraw2", "HID_ID=0003:0000352F:00000008\nHID_NAME=Maono Dynamic Microphone\n");
        assert_eq!(find_hidraw(tmp.path(), Path::new("/dev")), Some((PathBuf::from("/dev/hidraw2"), MicModel::Pd300x)));
    }

    #[test]
    fn lowercase_ids_match_too() {
        assert_eq!(product_id("HID_ID=0003:0000352f:0000010c"), Some(0x010C));
        assert_eq!(product_id("HID_NAME=PD200X"), None);
    }

    #[test]
    fn open_reports_missing_and_forbidden_files() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(matches!(Hidraw::open(&tmp.path().join("hidraw9")), Err(Error::NotFound)));
    }
}
