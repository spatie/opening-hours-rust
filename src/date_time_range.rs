use crate::{Error, PreciseTime, TimeRange};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, TimeZone};
use serde_json::Value;

/// A current opening range with calendar dates and timezone offsets attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateTimeRange {
    start: DateTime<FixedOffset>,
    end: DateTime<FixedOffset>,
    data: Value,
}

impl DateTimeRange {
    /// Inclusive opening date/time.
    pub fn start(&self) -> DateTime<FixedOffset> {
        self.start
    }
    /// Exclusive closing date/time.
    pub fn end(&self) -> DateTime<FixedOffset> {
        self.end
    }
    /// Range metadata.
    pub fn data(&self) -> &Value {
        &self.data
    }
    /// Attaches a range to the date containing the queried instant.
    pub fn from_time_range<T: TimeZone>(
        date: &DateTime<T>,
        range: &TimeRange,
    ) -> Result<Self, Error> {
        let mut opening_date = date.date_naive();
        if range.overflows_next_day()
            && PreciseTime::from_date_time(date).nanos() < range.end().nanos()
        {
            opening_date = opening_date.pred_opt().ok_or(Error::DateOverflow)?;
        }
        Self::on_date(opening_date, range, |wall| {
            crate::timezone::resolve_local(&date.timezone(), wall)
        })
    }

    pub(crate) fn on_date(
        date: NaiveDate,
        range: &TimeRange,
        resolve: impl Fn(NaiveDateTime) -> Result<DateTime<FixedOffset>, Error>,
    ) -> Result<Self, Error> {
        let start = resolve(range.start().to_date_time(date)?)?;
        let end_date = if range.overflows_next_day() {
            date.succ_opt().ok_or(Error::DateOverflow)?
        } else {
            date
        };
        Ok(Self {
            start,
            end: resolve(range.end().to_date_time(end_date)?)?,
            data: range.data().clone(),
        })
    }
}
