//! Calendar dates from second counts: pure arithmetic, no Toolbox call, so
//! any thread may use it (and the host tests compile this file by itself).
//!
//! The Mac's clock counts seconds since midnight, January 1, 1904, in local
//! time; std's `SystemTime` counts seconds since 1970 in UTC. A
//! [`DateTime`] is the calendar reading of either: the proleptic Gregorian
//! calendar (the one the Toolbox's `SecondsToDate` uses), with no leap
//! seconds.

/// Seconds from midnight, January 1, 1904 (the Mac's epoch) to midnight,
/// January 1, 1970 (std's `UNIX_EPOCH`).
pub const MAC_EPOCH_TO_UNIX_EPOCH: i64 = 2_082_844_800;

/// A date and a time of day, as the Toolbox's `DateTimeRec` has them.
///
/// Plain data (`Send`, `Copy`). Ordered by the moment it names: the year,
/// then the month, ..., then the second (`day_of_week` follows from those).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DateTime {
    /// The year, for example 2026.
    pub year: i32,
    /// 1 (January) to 12.
    pub month: u8,
    /// 1 to 31.
    pub day: u8,
    /// 0 to 23.
    pub hour: u8,
    /// 0 to 59.
    pub minute: u8,
    /// 0 to 59.
    pub second: u8,
    /// 1 (Sunday) to 7 (Saturday), as `DateTimeRec.dayOfWeek`.
    pub day_of_week: u8,
}

impl DateTime {
    /// The calendar reading of a count of seconds since midnight, January 1,
    /// 1970 (std's `UNIX_EPOCH`; negative: before it). The zone is the
    /// count's: UTC for `SystemTime`, local time after adding the offset
    /// (`os::local_date_time` does both).
    #[inline]
    pub const fn from_unix_seconds(secs: i64) -> DateTime {
        let days = secs.div_euclid(86_400);
        let rest = secs.rem_euclid(86_400);
        // Howard Hinnant's days_from_civil, the other way: day 0 is
        // 1970-01-01, an era is 400 years (146,097 days), March first.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
        // 1970-01-01 was a Thursday (5, counting Sunday as 1).
        let day_of_week = (days + 4).rem_euclid(7) + 1;
        DateTime {
            year: year as i32,
            month: month as u8,
            day: day as u8,
            hour: (rest / 3_600) as u8,
            minute: (rest / 60 % 60) as u8,
            second: (rest % 60) as u8,
            day_of_week: day_of_week as u8,
        }
    }

    /// The calendar reading of the Mac's clock: seconds since midnight,
    /// January 1, 1904, as `GetDateTime` gives them (local time). The same
    /// fields as the Toolbox's `SecondsToDate`, from any thread.
    #[inline]
    pub const fn from_mac_seconds(secs: u32) -> DateTime {
        DateTime::from_unix_seconds(secs as i64 - MAC_EPOCH_TO_UNIX_EPOCH)
    }

    /// The count of seconds since 1970 that this reading names (the
    /// inverse of [`from_unix_seconds`](DateTime::from_unix_seconds);
    /// `day_of_week` is not read). Fields out of range count on (a 13th
    /// month is January of the next year).
    #[inline]
    pub const fn to_unix_seconds(&self) -> i64 {
        // days_from_civil.
        let m = self.month as i64;
        let y = self.year as i64 - if m <= 2 { 1 } else { 0 };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146_097 + doe - 719_468;
        days * 86_400 + self.hour as i64 * 3_600 + self.minute as i64 * 60 + self.second as i64
    }
}

/// Where the Mac is and its time zone, as the Map control panel (Date & Time
/// on Mac OS 8 and 9) keeps them in parameter RAM (`ReadLocation`'s
/// `MachineLocation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Location {
    /// The latitude, a `Fract` of 90 degrees (0x4000_0000 is 90 degrees
    /// north; negative is south).
    pub latitude: i32,
    /// The longitude, a `Fract` of 90 degrees (positive is east).
    pub longitude: i32,
    /// Seconds east of UTC, the daylight saving hour included when
    /// [`dst`](Location::dst) is set: the Mac's clock minus UTC.
    pub gmt_offset: i32,
    /// Daylight saving time is on.
    pub dst: bool,
}

impl Location {
    /// From the raw record: `gmt_delta` is the 32-bit word whose low 24
    /// bits are the offset in seconds (two's complement, sign-extended here)
    /// and whose high byte is `dlsDelta` (bit 7: daylight saving time).
    #[inline]
    pub const fn from_raw(latitude: i32, longitude: i32, gmt_delta: i32) -> Location {
        let mut offset = gmt_delta & 0x00FF_FFFF;
        if offset & 0x0080_0000 != 0 {
            offset -= 0x0100_0000;
        }
        Location { latitude, longitude, gmt_offset: offset, dst: gmt_delta & (0x80 << 24) != 0 }
    }
}
