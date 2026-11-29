//! Calendar dates from the system clock, without a time zone database.
//!
//! The scope's validity dates are compared against today's date in UTC. The Python wrappers use
//! the local date; on NONOS the wall clock is UTC (RTC-seeded, NTP-corrected), so UTC is what the
//! system knows. Near midnight the two can differ by one day, which only moves the first and last
//! valid day by the local offset.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data {
    pub anno: i32,
    pub mese: u8,
    pub giorno: u8,
}

impl Data {
    pub fn nuova(anno: i32, mese: u8, giorno: u8) -> Option<Data> {
        if !(1..=12).contains(&mese) || giorno == 0 || giorno > giorni_nel_mese(anno, mese) {
            return None;
        }
        Some(Data { anno, mese, giorno })
    }

    /// Today's date in UTC.
    pub fn oggi() -> Data {
        let secondi = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Data::da_secondi(secondi)
    }

    /// The UTC date of a time in seconds since 1970-01-01.
    pub fn da_secondi(secondi: u64) -> Data {
        da_giorni((secondi / 86_400) as i64)
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.anno, self.mese, self.giorno)
    }
}

fn bisestile(anno: i32) -> bool {
    (anno % 4 == 0 && anno % 100 != 0) || anno % 400 == 0
}

fn giorni_nel_mese(anno: i32, mese: u8) -> u8 {
    match mese {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bisestile(anno) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The civil date of a day count from 1970-01-01 (Howard Hinnant's algorithm).
fn da_giorni(giorni: i64) -> Data {
    let z = giorni + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let giorno = (doy - (153 * mp + 2) / 5 + 1) as u8;
    let mese = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
    let anno = (yoe + era * 400 + if mese <= 2 { 1 } else { 0 }) as i32;
    Data { anno, mese, giorno }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn giorni_noti() {
        assert_eq!(
            da_giorni(0),
            Data {
                anno: 1970,
                mese: 1,
                giorno: 1
            }
        );
        assert_eq!(
            da_giorni(19_782),
            Data {
                anno: 2024,
                mese: 2,
                giorno: 29
            }
        );
        assert_eq!(
            da_giorni(20_781),
            Data {
                anno: 2026,
                mese: 11,
                giorno: 24
            }
        );
        assert_eq!(
            da_giorni(-1),
            Data {
                anno: 1969,
                mese: 12,
                giorno: 31
            }
        );
    }

    #[test]
    fn date_non_valide() {
        assert!(Data::nuova(2026, 2, 29).is_none());
        assert!(Data::nuova(2024, 2, 29).is_some());
        assert!(Data::nuova(2026, 13, 1).is_none());
        assert!(Data::nuova(2026, 4, 31).is_none());
    }
}
