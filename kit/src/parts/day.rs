use std::ffi::{CStr, c_char};
use std::sync::OnceLock;

/// A day of the calendar that most countries use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    year: i32,
    month: u8,
    day: u8,
}

/// The years that can be shown.
const YEARS: std::ops::RangeInclusive<i32> = 1..=9999;

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in(year: i32, month: u8) -> u8 {
    match month {
        2 => 28 + u8::from(is_leap(year)),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Day {
    /// Months and days start with 1. Nothing if there is no such day, such as February 30.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let is_good = YEARS.contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in(year, month)).contains(&day);
        is_good.then_some(Self { year, month, day })
    }

    /// The day that it is now, where the computer is.
    pub fn today() -> Self {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let now = now.map_or(0, |now| now.as_secs()) as libc::time_t;
        // SAFETY: both point to what lives here, and all zeros are a valid `tm`.
        let local = unsafe {
            let mut local: libc::tm = std::mem::zeroed();
            libc::localtime_r(&now, &mut local);
            local
        };
        let day = Self::new(
            local.tm_year + 1900,
            (local.tm_mon + 1) as u8,
            local.tm_mday as u8,
        );
        day.unwrap_or(Self::FIRST)
    }

    const FIRST: Self = Self {
        year: 1,
        month: 1,
        day: 1,
    };
    const LAST: Self = Self {
        year: 9999,
        month: 12,
        day: 31,
    };

    pub fn year(self) -> i32 {
        self.year
    }

    /// From 1 to 12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// From 1 to 31.
    pub fn day(self) -> u8 {
        self.day
    }

    /// How many days it is after January 1 of the year 1, which was a Monday.
    fn number(self) -> i32 {
        let before = self.year - 1;
        let months = (1..self.month).map(|month| i32::from(days_in(self.year, month)));
        before * 365 + before / 4 - before / 100
            + before / 400
            + months.sum::<i32>()
            + i32::from(self.day)
            - 1
    }

    fn of_number(number: i32) -> Self {
        let number = number.clamp(Self::FIRST.number(), Self::LAST.number());
        // (never too late, and at most a little too early)
        let mut year = (number / 366 + 1).max(1);
        let starts = |year| {
            Self {
                year,
                ..Self::FIRST
            }
            .number()
        };
        while starts(year + 1) <= number {
            year += 1;
        }
        let mut day = number - starts(year);
        let mut month = 1;
        while day >= i32::from(days_in(year, month)) {
            day -= i32::from(days_in(year, month));
            month += 1;
        }
        Self {
            year,
            month,
            day: day as u8 + 1,
        }
    }

    /// The day that is so many days later, or earlier with a number below zero.
    pub fn plus_days(self, days: i32) -> Self {
        Self::of_number(self.number().saturating_add(days))
    }

    /// The same day of another month, or the last one if that month is shorter.
    pub fn plus_months(self, months: i32) -> Self {
        let all = self.year * 12 + i32::from(self.month) - 1;
        let all = all.saturating_add(months).clamp(12, 9999 * 12 + 11);
        let (year, month) = (all / 12, (all % 12) as u8 + 1);
        Self {
            year,
            month,
            day: self.day.min(days_in(year, month)),
        }
    }

    pub(super) fn last_of_month(self) -> Self {
        Self {
            day: days_in(self.year, self.month),
            ..self
        }
    }

    pub(super) fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// From 0 for Monday to 6 for Sunday.
    pub fn weekday(self) -> u8 {
        (self.number() % 7) as u8
    }

    /// The number of its week as in ISO 8601: weeks start on Monday and belong to the year that has
    /// most of their days.
    pub fn week(self) -> u8 {
        let thursday = self.number() - i32::from(self.weekday()) + 3;
        let of = Self::of_number(thursday);
        let first = Self {
            year: of.year,
            ..Self::FIRST
        };
        ((thursday - first.number()) / 7 + 1) as u8
    }

    /// As people write it where the computer is, such as 01.01.2027.
    pub fn short(self) -> String {
        let usual = || format!("{}-{:02}-{:02}", self.year, self.month, self.day);
        region().write(self, c"%x").unwrap_or_else(usual)
    }

    /// The same with its weekday, such as Friday, 01/01/2027.
    pub fn long(self) -> String {
        format!(
            "{}, {}",
            region().days[usize::from(self.weekday())],
            self.short()
        )
    }
}

/// How days are written where the person lives. That is the setting `LC_TIME` of the desktop.
pub(super) struct Region {
    /// Nothing if the system doesn't know that region.
    locale: Option<Locale>,
    /// From January.
    pub months: [String; 12],
    /// From Monday, all of the word and a short form.
    pub days: [String; 7],
    pub short_days: [String; 7],
    /// The day that a week starts with, from 0 for Monday.
    pub first: u8,
}

struct Locale(libc::locale_t);

// SAFETY: nobody changes or frees it, and the system may read it from all threads.
unsafe impl Send for Locale {}
unsafe impl Sync for Locale {}

pub(super) fn region() -> &'static Region {
    static REGION: OnceLock<Region> = OnceLock::new();
    REGION.get_or_init(|| match cfg!(test) {
        true => Region::usual(),
        false => Region::of(c""),
    })
}

impl Region {
    fn usual() -> Self {
        let months = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let days = [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ];
        Self {
            locale: None,
            months: months.map(Into::into),
            days: days.map(Into::into),
            short_days: days.map(|day| day[..3].into()),
            first: 0,
        }
    }

    /// An empty name is the region of the person.
    fn of(name: &CStr) -> Self {
        // SAFETY: the name ends with a zero, and no other locale is changed.
        let locale =
            unsafe { libc::newlocale(libc::LC_TIME_MASK, name.as_ptr(), std::ptr::null_mut()) };
        if locale.is_null() {
            return Self::usual();
        }
        Self::read(locale).unwrap_or_else(Self::usual)
    }

    /// Nothing if it isn't in UTF-8.
    fn read(locale: libc::locale_t) -> Option<Self> {
        let word = |item: libc::nl_item| {
            // SAFETY: the locale is valid. The system keeps the text, which ends with a zero.
            let word = unsafe {
                let word: *const c_char = libc::nl_langinfo_l(item, locale);
                (!word.is_null()).then(|| CStr::from_ptr(word))?
            };
            let word = word.to_str().ok()?.trim();
            (!word.is_empty()).then(|| word.to_owned())
        };
        let words = |start: libc::nl_item, count: libc::nl_item| {
            (0..count)
                .map(|n| word(start + n))
                .collect::<Option<Vec<_>>>()
        };
        // (some languages have another word for a month without a day)
        #[cfg(target_env = "gnu")]
        let alone = words(0x2006f, 12);
        #[cfg(not(target_env = "gnu"))]
        let alone = None;
        let months = alone.or_else(|| words(libc::MON_1, 12))?;
        // (they start with Sunday)
        let (mut days, mut short_days) = (words(libc::DAY_1, 7)?, words(libc::ABDAY_1, 7)?);
        days.rotate_left(1);
        short_days.rotate_left(1);
        Some(Self {
            locale: Some(Locale(locale)),
            months: months.try_into().ok()?,
            days: days.try_into().ok()?,
            short_days: short_days.try_into().ok()?,
            first: Self::first_day(locale),
        })
    }

    #[cfg(target_env = "gnu")]
    fn first_day(locale: libc::locale_t) -> u8 {
        // SAFETY: the C library always has these two. The first one is a number in place of a
        // pointer: the day that the week is counted from. The second one points to one byte.
        let (from, first) = unsafe {
            let from = libc::nl_langinfo_l(0x20066, locale) as usize as u32;
            (from, *libc::nl_langinfo_l(0x20068, locale) as u8)
        };
        // (1997-12-01 was a Monday, and the other ones count from Sunday)
        let sunday = if from == 19_971_201 { 0 } else { 6 };
        (sunday + first.clamp(1, 7) - 1) % 7
    }

    #[cfg(not(target_env = "gnu"))]
    fn first_day(_: libc::locale_t) -> u8 {
        0
    }

    fn write(&self, day: Day, form: &CStr) -> Option<String> {
        let locale = self.locale.as_ref()?.0;
        let mut text = [0u8; 128];
        // SAFETY: all zeros are a valid `tm`, and it writes no more than there is room for.
        let length = unsafe {
            let mut time: libc::tm = std::mem::zeroed();
            time.tm_year = day.year - 1900;
            time.tm_mon = i32::from(day.month) - 1;
            time.tm_mday = i32::from(day.day);
            time.tm_wday = i32::from((day.weekday() + 1) % 7);
            let to = text.as_mut_ptr().cast();
            libc::strftime_l(to, text.len(), form.as_ptr(), &time, locale)
        };
        let text = std::str::from_utf8(&text[..length]).ok()?;
        (!text.is_empty()).then(|| text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u8, day: u8) -> Day {
        Day::new(year, month, day).unwrap()
    }

    #[test]
    fn every_day_has_its_number_weekday_and_week() {
        for (at, weekday, week) in [
            (day(2027, 1, 1), 4, 53),
            (day(2027, 1, 4), 0, 1),
            (day(2024, 12, 30), 0, 1),
            (day(2020, 12, 31), 3, 53),
            (day(2000, 2, 29), 1, 9),
            (day(1970, 1, 1), 3, 1),
        ] {
            assert_eq!((at.weekday(), at.week()), (weekday, week), "{at:?}");
        }
        // (the years before and after 1900, 2000 and 2100, and the ends)
        for (from, to) in [(1, 9), (1890, 2110), (9990, 9999)] {
            let from = Day {
                year: from,
                ..Day::FIRST
            };
            let to = Day {
                year: to,
                ..Day::LAST
            };
            let mut before = from;
            for number in from.number() + 1..=to.number() {
                let now = Day::of_number(number);
                assert!(now > before && now.number() == number, "{now:?}");
                before = now;
            }
            assert_eq!(before, to);
        }
        assert_eq!(Day::new(2027, 2, 29), None);
        assert_eq!(Day::new(2027, 13, 1), None);
    }

    #[test]
    fn months_can_be_shorter() {
        assert_eq!(day(2027, 1, 31).plus_months(1), day(2027, 2, 28));
        assert_eq!(day(2028, 3, 31).plus_months(-1), day(2028, 2, 29));
        assert_eq!(day(2027, 1, 5).plus_months(-1), day(2026, 12, 5));
        assert_eq!(day(2027, 12, 31).plus_days(1), day(2028, 1, 1));
        assert_eq!(Day::LAST.plus_days(5), Day::LAST);
        assert_eq!(Day::LAST.plus_months(5).year(), 9999);
        assert_eq!(Day::FIRST.plus_months(-5).year(), 1);
    }

    #[test]
    fn the_region_says_how_days_are_written() {
        let usual = Region::of(c"no such region");
        assert_eq!((usual.first, &*usual.months[0]), (0, "January"));
        // (not every computer has these)
        for (name, month, short, first, text) in [
            (c"de_DE.UTF-8", "Januar", "Fr", 0, "01.01.2027"),
            (c"en_US.UTF-8", "January", "Fri", 6, "01/01/2027"),
        ] {
            let region = Region::of(name);
            if region.locale.is_some() {
                assert_eq!(region.months[0], month);
                assert_eq!(region.short_days[4], short);
                assert_eq!(region.first, first, "{name:?}");
                let found = region.write(day(2027, 1, 1), c"%x");
                assert_eq!(found.as_deref(), Some(text));
            }
        }
    }
}
