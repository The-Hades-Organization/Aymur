#![allow(dead_code)]
use std::{io, time::Duration};

use aymur_core::{backup::Store, device::Transport};

type Hook = Box<dyn FnMut(&mut Vec<u8>, u16, &mut Vec<u8>) + Send>;

/// A device that fails on demand. Its memory is the sample one.
pub struct Fake {
    pub memory: Vec<u8>,
    pub log: Vec<Vec<u8>>,
    pub calls: usize,
    /// From this call on, everything fails.
    pub fail_at: Option<usize>,
    /// These readings always fail.
    pub stall: Vec<u16>,
    pub ignore_writes: bool,
    /// Changes the memory at each write (a side effect).
    pub on_write: Option<fn(&mut Vec<u8>)>,
    pub on_read: Option<Hook>,
    last: Vec<u8>,
}

impl Fake {
    pub fn new() -> Self {
        let memory = aymur_core::sample::memory();
        Self {
            memory,
            log: vec![],
            calls: 0,
            fail_at: None,
            stall: vec![],
            ignore_writes: false,
            on_write: None,
            on_read: None,
            last: vec![],
        }
    }
    pub fn sent(&self, command: u8) -> Vec<Vec<u8>> {
        self.log.iter().filter(|r| r[1] == command).cloned().collect()
    }
    pub fn commits(&self) -> Vec<u8> {
        self.sent(0xf1).iter().map(|r| r[3]).collect()
    }
    pub fn reset(&mut self) {
        (self.calls, self.fail_at) = (0, None);
        self.log.clear();
    }
    fn tick(&mut self) -> io::Result<()> {
        self.calls += 1;
        match self.fail_at {
            Some(n) if self.calls >= n => Err(io::Error::other("falha injetada")),
            _ => Ok(()),
        }
    }
}

impl Transport for Fake {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.tick()?;
        assert!(
            matches!((report[0], report.len()), (2, 16) | (3, 64)),
            "tamanho de relatório: {report:02x?}"
        );
        self.log.push(report.to_vec());
        self.last = report.to_vec();
        if report[1] == 0xf3 && !self.ignore_writes {
            let (a, n) = (
                usize::from(report[2]) | usize::from(report[3]) << 8,
                usize::from(report[4]),
            );
            self.memory[a..a + n].copy_from_slice(&report[8..8 + n]);
            if let Some(hook) = self.on_write {
                hook(&mut self.memory);
            }
        }
        Ok(())
    }
    fn get(&mut self, id: u8, _size: usize) -> io::Result<Vec<u8>> {
        self.tick()?;
        let (a, n) = (u16::from(self.last[2]) | u16::from(self.last[3]) << 8, self.last[4]);
        if self.stall.contains(&a) {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        }
        let flash = (0x6000 + a) & !1;
        let mut reply = vec![id, 8, flash as u8, (flash >> 8) as u8, n, 0, 0xfa, 0xfa];
        reply.extend_from_slice(&self.memory[usize::from(a)..usize::from(a) + usize::from(n)]);
        if let Some(hook) = &mut self.on_read {
            hook(&mut self.memory, a, &mut reply);
        }
        Ok(reply)
    }
    fn pause(&mut self, _time: Duration) {}
}

pub fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store {
        dir: dir.path().join("backups"),
        sim: false,
    };
    (dir, store)
}
