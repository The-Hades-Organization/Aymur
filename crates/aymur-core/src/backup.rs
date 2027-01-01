use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::PathBuf,
};

use serde_json::{Value, json};

use crate::{
    Error, Result,
    lang::Words,
    memory::{self, Memory, addresses, check},
    words,
};

const VERSION: u64 = 2;
const DEVICE: &str = "04d9:fc38";

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub file: String,
    pub when: String,
    pub kind: String,
    pub restorable: bool,
}

/// The folder of backups, in the format of `m602-dpi`.
pub struct Store {
    pub dir: PathBuf,
    pub sim: bool,
}

pub struct Backup {
    pub memory: Memory,
    pub restorable: bool,
    pub problem: Option<String>,
}

fn refused<T>(message: Words) -> Result<T> {
    Err(Error::Refused(message))
}

/// `kind-YYYYMMDD-HHMMSS-micros.json` to kind and date. Any other name is not a backup.
fn parse_name(file: &str) -> Option<(&str, String)> {
    let mut parts = file.strip_suffix(".json")?.rsplitn(4, '-');
    let (micros, time, date, kind) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let digits = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let name_ok = !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
    (name_ok && digits(date, 8) && digits(time, 6) && digits(micros, 6)).then(|| {
        let (d, t) = (date, time);
        (
            kind,
            format!(
                "{}-{}-{}T{}:{}:{}",
                &d[..4],
                &d[4..6],
                &d[6..],
                &t[..2],
                &t[2..4],
                &t[4..]
            ),
        )
    })
}

impl Store {
    /// Keeps `memory` as it is. It can be restored only if it is recognized and there is no `problem`.
    pub fn save(&self, kind: &str, memory: &Memory, problem: Option<Words>) -> Result<String> {
        // In Portuguese whatever the screen shows, as `m602-dpi` writes it.
        let problem = problem.or_else(|| check(memory).err().map(|e| e.words())).map(|p| p.pt);
        let cells: serde_json::Map<_, _> = memory.iter().map(|(a, v)| (format!("{a:04x}"), json!(v))).collect();
        let content = json!({"version": VERSION, "device": DEVICE, "sim": self.sim, "restorable": problem.is_none(),
            "problem": problem, "memory": cells});
        let file = format!(
            "{kind}-{}.json",
            jiff::ZonedDateTime::now().strftime("%Y%m%d-%H%M%S-%6f")
        );
        fs::create_dir_all(&self.dir)?;
        let mut out = fs::File::create_new(self.dir.join(&file))?;
        out.write_all(content.to_string().as_bytes())?;
        out.sync_all()?;
        Ok(file)
    }

    fn parse(&self, file: &str) -> Result<Value> {
        if parse_name(file).is_none() {
            return refused(words!("Invalid backup name", "Nome de backup inválido"));
        }
        let text = fs::read_to_string(self.dir.join(file)).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => Error::Refused(words!("Backup not found", "Backup não encontrado")),
            _ => Error::Io(e),
        })?;
        serde_json::from_str(&text).or_else(|_| {
            refused(words!(
                "The backup file is damaged",
                "O arquivo de backup está danificado"
            ))
        })
    }

    pub fn load(&self, file: &str) -> Result<Backup> {
        let content = self.parse(file)?;
        if content["version"] != VERSION || content["device"] != DEVICE {
            return refused(words!(
                "The file is not a backup of this mouse",
                "O arquivo não é um backup deste mouse"
            ));
        }
        if content["sim"] != false && !self.sim {
            return refused(words!(
                "The backup came from the simulator and is not for the real mouse",
                "O backup veio do simulador e não serve para o mouse real"
            ));
        }
        let cell = |(key, value): (&String, &Value)| {
            Some((u16::from_str_radix(key, 16).ok()?, u8::try_from(value.as_u64()?).ok()?))
        };
        let memory: Option<Memory> = content["memory"].as_object().and_then(|m| m.iter().map(cell).collect());
        let Some(memory) = memory else {
            return refused(words!(
                "The backup has invalid values",
                "O backup tem valores inválidos"
            ));
        };
        let needed = memory::settings();
        let known: BTreeSet<u16> = addresses(&needed).chain(addresses(&memory::macros())).collect();
        if memory.keys().any(|a| !known.contains(a)) {
            return refused(words!(
                "The backup has unknown addresses",
                "O backup tem endereços desconhecidos"
            ));
        }
        if addresses(&needed).any(|a| !memory.contains_key(&a)) {
            return refused(words!("The backup is incomplete", "O backup está incompleto"));
        }
        let problem = content["problem"].as_str().map(str::to_owned);
        Ok(Backup {
            memory,
            restorable: content["restorable"] == true,
            problem,
        })
    }

    /// Newest first.
    pub fn list(&self) -> Result<Vec<Entry>> {
        let dir = match fs::read_dir(&self.dir) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            other => other?,
        };
        let mut found = vec![];
        for item in dir {
            let Ok(file) = item?.file_name().into_string() else {
                continue;
            };
            let Some((kind, when)) = parse_name(&file) else {
                continue;
            };
            let stamp = file[kind.len()..].to_owned();
            let restorable = self.load(&file).is_ok_and(|b| b.restorable);
            found.push((
                stamp,
                Entry {
                    kind: kind.into(),
                    when,
                    restorable,
                    file,
                },
            ));
        }
        found.sort_by(|a, b| b.0.cmp(&a.0));
        Ok(found.into_iter().map(|(_, entry)| entry).collect())
    }
}
