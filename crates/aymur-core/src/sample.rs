//! A mouse that does not exist, for the tests and to try the app without one. Its settings are made up.

use std::{
    io,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use crate::{
    device::Transport,
    memory::{ACTIVE, LIGHTS, PROFILES, RATES, buttons, level_address},
};

/// A whole memory in the format [`crate::memory::check`] accepts.
pub fn memory() -> Vec<u8> {
    const LEVELS: [[u8; 2]; 5] = [[0x15, 0], [0x20, 0], [0x2b, 0], [0x3f, 0], [0x30, 2]];
    const LIGHT: [[u8; 7]; 5] = [
        [0xff, 0x66, 0x00, 2, 8, 0, 3],
        [0x00, 0x00, 0xff, 1, 4, 4, 2],
        [0x00, 0xff, 0x00, 1, 4, 4, 1],
        [0xff, 0x00, 0xff, 1, 2, 2, 3],
        [0xff, 0xff, 0x00, 0, 4, 0, 3],
    ];
    const BUTTONS: [[u8; 2]; 9] = [
        [0x81, 0],
        [0x82, 0],
        [0x83, 0],
        [0x85, 0],
        [0x84, 0],
        [0x88, 0],
        [0x9b, 4],
        [0x8b, 0],
        [0x8c, 0],
    ];
    let mut memory = vec![0; 0x10000];
    let mut put = |start: u16, data: &[u8]| memory[usize::from(start)..][..data.len()].copy_from_slice(data);
    put(ACTIVE, &[0]);
    for profile in 0..5 {
        put(PROFILES[profile], &[[0, 1, 2, 0, 4][profile]]);
        put(LIGHTS[profile], &LIGHT[profile]);
        put(RATES[profile], &[if profile == 3 { 1 } else { 2 }]);
        for (level, [low, high]) in (0..).zip(LEVELS) {
            put(level_address(profile, level), &[1, low, high, low, high]);
        }
        for (address, code) in buttons(profile).into_iter().zip(BUTTONS) {
            put(address, &code);
        }
    }
    // The first one was changed by its owner: one level, off the scale, and a button that differs.
    put(level_address(0, 0), &[1, 0x19, 0, 0x19, 0]);
    for level in 1..5 {
        put(level_address(0, level), &[0]);
    }
    put(buttons(0)[4], &[0x83]);
    memory
}

/// Clones are links to the same mouse.
#[derive(Clone)]
pub struct Sample {
    memory: Arc<Mutex<Vec<u8>>>,
    last: Vec<u8>,
}

impl Default for Sample {
    fn default() -> Self {
        Self {
            memory: Arc::new(Mutex::new(memory())),
            last: vec![0; 5],
        }
    }
}

impl Sample {
    pub fn with<T>(&self, action: impl FnOnce(&mut Vec<u8>) -> T) -> T {
        action(&mut self.memory.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn asked(report: &[u8]) -> (u16, usize) {
        (u16::from_le_bytes([report[2], report[3]]), report[4].into())
    }
}

impl Transport for Sample {
    fn send(&mut self, report: &[u8]) -> io::Result<()> {
        self.last = report.to_vec();
        if report[1] == 0xf3 {
            let (start, size) = Self::asked(report);
            self.with(|memory| memory[start.into()..][..size].copy_from_slice(&report[8..8 + size]));
        }
        Ok(())
    }

    fn get(&mut self, id: u8, _size: usize) -> io::Result<Vec<u8>> {
        let (start, size) = Self::asked(&self.last);
        let [low, high] = ((0x6000 + start) & !1).to_le_bytes();
        let mut reply = vec![id, 8, low, high, self.last[4], 0, 0xfa, 0xfa];
        self.with(|memory| reply.extend(&memory[start.into()..][..size]));
        Ok(reply)
    }

    fn pause(&mut self, time: Duration) {
        // Long enough to see the app at work, short enough for the tests.
        std::thread::sleep(time / 20);
    }
}
