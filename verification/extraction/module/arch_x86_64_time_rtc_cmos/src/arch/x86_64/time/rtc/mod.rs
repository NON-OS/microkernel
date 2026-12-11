// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/rtc/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/bcd.rs"]
pub mod bcd;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/calendar.rs"]
pub mod calendar;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/cmos.rs"]
pub mod cmos;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/conversion.rs"]
pub mod conversion;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/error.rs"]
pub mod error;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/state.rs"]
pub mod state;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/types/mod.rs"]
pub mod types;

#[path = "../../../../../../../../../src/arch/x86_64/time/rtc/unix.rs"]
pub mod unix;

pub use bcd::is_valid_bcd;
pub use calendar::day_of_year;
pub use cmos::{cmos_read, cmos_write, inb, outb, read_cmos, read_register, write_cmos, write_register};
pub use constants::Register;
pub use conversion::{bcd_to_bin, bin_to_bcd, datetime_to_unix, day_name, day_of_week, days_in_month, is_leap_year, month_name, unix_to_datetime};
pub use error::{RtcError, RtcResult};
pub use state::{get_statistics, get_timezone_offset, init, is_battery_good, is_initialized, is_updating, set_timezone_offset, RtcState, INITIALIZED, RTC_STATE, STATS_ALARM_INTS, STATS_LAST_TIMESTAMP, STATS_PERIODIC_INTS, STATS_READS, STATS_UPDATE_INTS, STATS_WRITES};
pub use types::{PeriodicRate, RtcAlarm, RtcStatistics, RtcTime};
