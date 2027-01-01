# Protocol

Feature reports on interface 2 (hidraw): report 2 has 16 bytes, report 3 has 64.

| Command | Bytes after the report id |
|---|---|
| Open, close | `f5 00`, `f5 01` |
| Read | `f2 lo hi n` |
| Write | `f3 lo hi n 00 00 00` and up to 8 bytes |
| Commit | `f1 02 code` |

A read answers `id 08 lo hi n 00 fa fa` and `n` bytes, where the address is `(0x6000 + address) & !1`.

## Map

| Address | What |
|---|---|
| `0x2c` | active profile, 0 to 4 |
| `0x32`, `34`, `36`, `38`, `3a` | polling rate of each profile: 1, 2, 4, 8 for 1000, 500, 250, 125 Hz |
| `0x42`, `0x102`, `0x1b2`, `0x262`, `0x312` | level in use, zero, and five levels of `on Xlo Xhi Ylo Yhi spare` |
| `0x82`, `0x142`, `0x1f2`, `0x2a2`, `0x352` | buttons, 4 bytes each, at +0, 4, 8, 12, 16, 20, 28, 40, 44 |
| `0x449 + 8p` | red, green, blue, mode, speed, mode, brightness |
| `0x478 + 50i` | macros: kept in backups, never written |

Light modes: `01 02` fixed, `01 04` breathing, `01 08` rainbow, `02 00` wave, `00 00` off. Only the first two use the color.

DPI codes: 37.5 per unit of the low byte, times 1, 2 or 4 by the high byte. Factory: 800 `15`, 1200 `20`, 1600 `2b`, 2400 `3f`, 7200 `30 02`.

## Where it comes from

The commands, the map and the factory DPI codes started from [mouse_m908](https://github.com/dokutan/mouse_m908) (GPL-3.0), which names this USB id M607, and were then checked against a real mouse as listed below. No code of it is here.

## Measured on a real mouse

- The header of the replies, the bytes of every setting, and that two whole readings agree.
- A DPI write with commit `10` changes only what was asked and survives a replug.

## Assumed

- The names of light modes and buttons come from the tables of `mouse_m908`, for sibling models.
- The commits of a restore (`2 10`, `10`, `1`, `4 1 2 8`) and of a light (`4`) come from USB captures of the original software, published in [issue 25](https://github.com/dokutan/mouse_m908/issues/25) of `mouse_m908`.
- The scale of DPI between the factory codes.
- An axis at zero stops the movement on a sibling, so both axes are always written the same.
