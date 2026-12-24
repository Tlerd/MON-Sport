use time::{Date, Duration};

use crate::error::AppError;
use crate::shared::booking_time::{start_of_day_vn, vn_month_days};
use crate::shared::convert::instant_ms;
use crate::shared::finance::FinancialPeriod;
use crate::shared::messages::MSG_FINANCE_QUERY;

pub const DAY_MS_I64: i64 = 86_400_000;
pub const HOUR_MS_I64: i64 = 3_600_000;

pub struct ChartSlot {
    pub label: String,
    pub start_ms: i64,
    pub end_ms: i64,
}

pub struct PeriodWindow {
    pub start_ms: i64,
    pub end_ms: i64,
    pub total_days: i64,
    pub slots: Vec<ChartSlot>,
}

fn day_window(anchor_ms: i64, opens_at: i32, closes_at: i32) -> PeriodWindow {
    let start_hour = opens_at.div_euclid(60);
    let end_hour = (closes_at + 59).div_euclid(60);
    let mut slots = Vec::new();
    for h in start_hour..end_hour {
        let slot_start = anchor_ms + i64::from(h) * HOUR_MS_I64;
        slots.push(ChartSlot {
            label: format!("{h:02}:00"),
            start_ms: slot_start,
            end_ms: slot_start + HOUR_MS_I64,
        });
    }
    PeriodWindow {
        start_ms: anchor_ms,
        end_ms: anchor_ms + DAY_MS_I64 - 1,
        total_days: 1,
        slots,
    }
}

fn week_window(anchor_date: Date, anchor_ms: i64) -> Option<PeriodWindow> {
    let days_from_monday = i64::from(anchor_date.weekday().number_days_from_monday());
    let monday_date = anchor_date.checked_sub(Duration::days(days_from_monday))?;
    let start_ms = anchor_ms - days_from_monday * DAY_MS_I64;
    let day_labels = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
    let mut slots = Vec::with_capacity(7);
    for (idx, day_label) in day_labels.iter().enumerate() {
        let offset = idx as i64;
        let day_start = start_ms + offset * DAY_MS_I64;
        let day_date = monday_date.checked_add(Duration::days(offset))?;
        let d_num = day_date.day();
        let m_num = u8::from(day_date.month());
        slots.push(ChartSlot {
            label: format!("{day_label} {d_num:02}/{m_num:02}"),
            start_ms: day_start,
            end_ms: day_start + DAY_MS_I64,
        });
    }
    Some(PeriodWindow {
        start_ms,
        end_ms: start_ms + 7 * DAY_MS_I64 - 1,
        total_days: 7,
        slots,
    })
}

fn month_window(anchor_date: Date) -> Result<PeriodWindow, AppError> {
    let year = anchor_date.year();
    let month = anchor_date.month();
    let month_num = u8::from(month);
    let first_ymd = format!("{year:04}-{month_num:02}-01");
    let start_dt =
        start_of_day_vn(&first_ymd).ok_or_else(|| AppError::bad_request(MSG_FINANCE_QUERY))?;
    let start_ms = instant_ms(start_dt)?;
    let last_day =
        vn_month_days(year, month).ok_or_else(|| AppError::bad_request(MSG_FINANCE_QUERY))?;
    let total_days = i64::from(last_day);
    let mut slots = Vec::with_capacity(usize::from(last_day));
    for i in 1..=last_day {
        let day_start = start_ms + i64::from(i - 1) * DAY_MS_I64;
        slots.push(ChartSlot {
            label: format!("{i:02}/{month_num:02}"),
            start_ms: day_start,
            end_ms: day_start + DAY_MS_I64,
        });
    }
    Ok(PeriodWindow {
        start_ms,
        end_ms: start_ms + total_days * DAY_MS_I64 - 1,
        total_days,
        slots,
    })
}

pub fn build_window(
    period: FinancialPeriod,
    anchor_date: Date,
    anchor_ms: i64,
    opens_at: i32,
    closes_at: i32,
) -> Result<PeriodWindow, AppError> {
    match period {
        FinancialPeriod::Day => Ok(day_window(anchor_ms, opens_at, closes_at)),
        FinancialPeriod::Week => week_window(anchor_date, anchor_ms)
            .ok_or_else(|| AppError::bad_request(MSG_FINANCE_QUERY)),
        FinancialPeriod::Month => month_window(anchor_date),
    }
}
