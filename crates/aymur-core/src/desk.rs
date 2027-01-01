//! One operation at a time, each on its own link: what the app calls.

use crate::{
    Result,
    backup::{Entry, Store},
    device::Transport,
    lang::Words,
    ops::{self, Difference, Light, Written},
    state::State,
};

pub type Connect = Box<dyn Fn() -> Result<Box<dyn Transport>> + Send + Sync>;

pub struct Desk {
    pub connect: Connect,
    pub store: Store,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    pub state: State,
    /// The backup of how the mouse was left. Comparing with it after a replug proves that it was kept.
    pub after: Option<String>,
    pub unchanged: bool,
    pub warnings: Vec<Words>,
}

impl Done {
    fn written(written: Written) -> Result<Self> {
        let Written {
            memory,
            after,
            unchanged,
            ..
        } = written;
        Ok(Self {
            state: State::read(&memory)?,
            after,
            unchanged,
            warnings: vec![],
        })
    }
}

impl Desk {
    pub fn state(&self) -> Result<State> {
        State::read(&ops::read_state(&mut *(self.connect)()?)?)
    }

    pub fn set_dpi(&self, profile: u8, level: u8, dpi: u16) -> Result<Done> {
        Done::written(ops::set_dpi(&mut *(self.connect)()?, &self.store, profile, level, dpi)?)
    }

    pub fn set_light(&self, profile: u8, light: &Light) -> Result<Done> {
        Done::written(ops::set_light(&mut *(self.connect)()?, &self.store, profile, light)?)
    }

    /// Why the new backup cannot be restored, if so.
    pub fn backup(&self) -> Result<Option<Words>> {
        Ok(ops::full_backup(&mut *(self.connect)()?, &self.store)?.1)
    }

    pub fn backups(&self) -> Result<Vec<Entry>> {
        self.store.list()
    }

    pub fn compare(&self, file: &str) -> Result<Vec<Difference>> {
        ops::compare(&mut *(self.connect)()?, &self.store, file)
    }

    pub fn restore(&self, file: &str) -> Result<Done> {
        let done = ops::restore(&mut *(self.connect)()?, &self.store, file)?;
        Ok(Done {
            state: State::read(&done.memory)?,
            after: done.after,
            unchanged: done.written == 0,
            warnings: done.warnings,
        })
    }
}
