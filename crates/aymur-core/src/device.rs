use std::{
    io,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use crate::{Error, Result, words};

const READ_PAUSE: Duration = Duration::from_millis(10);
const WRITE_PAUSE: Duration = Duration::from_millis(20);
const COMMIT_PAUSE: Duration = Duration::from_millis(200);

/// A channel of feature reports. The first byte of a report is its id.
pub trait Transport {
    fn send(&mut self, report: &[u8]) -> io::Result<()>;
    fn get(&mut self, id: u8, size: usize) -> io::Result<Vec<u8>>;
    fn pause(&mut self, time: Duration) {
        std::thread::sleep(time);
    }
}

pub struct Session<'a>(&'a mut dyn Transport);

static TURN: Mutex<()> = Mutex::new(());

/// Waits for the operation under way and holds the next ones: quitting midway would leave a write undone.
pub fn hold() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Opens the configuration, runs `action` and always closes, also when `action` fails.
pub fn with_session<T>(transport: &mut dyn Transport, action: impl FnOnce(&mut Session<'_>) -> Result<T>) -> Result<T> {
    let _turn = hold();
    let mut session = Session(transport);
    session.request(2, &[0xf5, 0], READ_PAUSE)?;
    let result = action(&mut session);
    let closed = session.request(2, &[0xf5, 1], READ_PAUSE);
    // The failure of `action` matters more than the one of closing.
    let value = result?;
    closed?;
    Ok(value)
}

impl Session<'_> {
    fn request(&mut self, report: u8, body: &[u8], pause: Duration) -> Result<()> {
        let mut packet = vec![0; report_size(report)];
        packet[0] = report;
        packet[1..=body.len()].copy_from_slice(body);
        self.0.send(&packet)?;
        self.0.pause(pause);
        Ok(())
    }

    pub fn read(&mut self, report: u8, address: u16, size: u8) -> Result<Vec<u8>> {
        let [low, high] = address.to_le_bytes();
        self.request(report, &[0xf2, low, high, size], READ_PAUSE)?;
        let reply = self.0.get(report, report_size(report))?;
        // The mouse answers with the address in flash, rounded down to even, and only the bytes asked for.
        let [low, high] = ((0x6000 + address) & !1).to_le_bytes();
        match reply.split_at_checked(8) {
            Some((head, data))
                if head == [report, 8, low, high, size, 0, 0xfa, 0xfa] && data.len() == usize::from(size) =>
            {
                Ok(data.to_vec())
            }
            _ => Err(Error::Refused(words!(
                "Unexpected answer from the mouse to {address:#06x}: {reply:02x?}",
                "Resposta inesperada do mouse para {address:#06x}: {reply:02x?}"
            ))),
        }
    }

    pub fn write(&mut self, address: u16, data: &[u8]) -> Result<()> {
        let [low, high] = address.to_le_bytes();
        let size = u8::try_from(data.len()).ok().filter(|n| (1..=8).contains(n));
        let size =
            size.ok_or_else(|| Error::Refused(words!("Invalid size to write", "Tamanho de gravação inválido")))?;
        let body = [&[0xf3, low, high, size, 0, 0, 0], data].concat();
        self.request(2, &body, WRITE_PAUSE)
    }

    pub fn commit(&mut self, code: u8) -> Result<()> {
        self.request(2, &[0xf1, 2, code], COMMIT_PAUSE)
    }
}

fn report_size(report: u8) -> usize {
    if report == 3 { 64 } else { 16 }
}
