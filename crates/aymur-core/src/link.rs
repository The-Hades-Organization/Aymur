//! Links to the device: the mouse (hidraw) and the simulator (UDP).
use std::{
    fs::{File, TryLockError},
    io,
    net::{SocketAddr, UdpSocket},
    time::Duration,
};

use hidapi::{HidApi, HidDevice};

use crate::{Error, Result, device::Transport, words};

const VENDOR: u16 = 0x04d9;
const PRODUCT: u16 = 0xfc38;
const INTERFACE: i32 = 2;

pub struct Mouse {
    device: HidDevice,
    /// The lock `m602-dpi` takes too. Released when the link is dropped.
    _lock: File,
}

impl Mouse {
    pub fn connect() -> Result<Box<dyn Transport>> {
        let other = |e| Error::Io(io::Error::other(e));
        let api = HidApi::new().map_err(other)?;
        let mut paths: Vec<_> = api
            .device_list()
            .filter(|d| (d.vendor_id(), d.product_id(), d.interface_number()) == (VENDOR, PRODUCT, INTERFACE))
            .map(|d| d.path().to_owned())
            .collect();
        // The list repeats the path for each usage the interface declares.
        paths.sort();
        paths.dedup();
        let path = match paths.as_slice() {
            [] => return Err(Error::Missing),
            [path] => path,
            _ => {
                return Err(Error::Refused(words!(
                    "There is more than one mouse of this model: leave only one connected",
                    "Há mais de um mouse deste modelo: deixe só um conectado"
                )));
            }
        };
        let name = path.to_str().map_err(|e| Error::Io(io::Error::other(e)))?;
        let lock = File::options().read(true).write(true).open(name)?;
        lock.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => Error::Busy,
            TryLockError::Error(e) => Error::Io(e),
        })?;
        let device = api.open_path(path).map_err(other)?;
        // The path may have gone to another device between listing and opening.
        let info = device.get_device_info().map_err(other)?;
        if (info.vendor_id(), info.product_id(), info.interface_number()) != (VENDOR, PRODUCT, INTERFACE) {
            return Err(Error::Missing);
        }
        Ok(Box::new(Self { device, _lock: lock }))
    }
}

impl Transport for Mouse {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.device.send_feature_report(report).map_err(io::Error::other)
    }

    fn get(&mut self, id: u8, size: usize) -> io::Result<Vec<u8>> {
        let mut reply = vec![0; size];
        reply[0] = id;
        let size = self.device.get_feature_report(&mut reply).map_err(io::Error::other)?;
        reply.truncate(size);
        Ok(reply)
    }
}

/// The same protocol, one report per datagram. Every send is answered.
pub struct Simulator {
    socket: UdpSocket,
    last: Vec<u8>,
}

impl Simulator {
    pub fn connect(address: SocketAddr) -> Result<Box<dyn Transport>> {
        let socket = UdpSocket::bind("127.0.0.1:0")?;
        socket.set_read_timeout(Some(Duration::from_secs(3)))?;
        socket.connect(address)?;
        Ok(Box::new(Self { socket, last: vec![] }))
    }
}

impl Transport for Simulator {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.socket.send(report)?;
        let mut buffer = [0; 512];
        let size = self.socket.recv(&mut buffer)?;
        self.last = buffer[..size].to_vec();
        Ok(())
    }

    fn get(&mut self, _id: u8, _size: usize) -> io::Result<Vec<u8>> {
        Ok(self.last.clone())
    }
}
