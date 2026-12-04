//! Core rules for Pockets. Pure logic with no I/O, so it can be tested directly.
//!
//! Money is stored as integer cents. Time is stored as Unix seconds.

use std::fmt;

use chrono::{Datelike, Local, TimeZone, Timelike};

pub type Id = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BillingType {
    /// Billed per tracked hour at the project's hourly rate.
    Hourly,
    /// Billed per milestone. Tracked time does not change the invoice amount.
    FixedPrice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectStatus {
    Active,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoiceStatus {
    Draft,
    Sent,
    Paid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    /// An end time is before its start time.
    EndBeforeStart,
    /// A rate or amount is negative.
    NegativeAmount,
    /// Integer arithmetic overflowed.
    Overflow,
    /// The invoice status change is not allowed.
    InvalidTransition {
        from: InvoiceStatus,
        to: InvoiceStatus,
    },
    /// Hourly invoicing was requested for a fixed-price project, or the reverse.
    WrongBillingType {
        expected: BillingType,
        actual: BillingType,
    },
    /// There are no unbilled items to put on an invoice.
    NothingToInvoice,
    /// The entry is already on an invoice and cannot be edited.
    EntryLocked(Id),
    /// The milestone is already on an invoice, so its price cannot change.
    MilestoneLocked(Id),
    /// A date was not `YYYY-MM-DD`.
    InvalidDate(String),
    /// A month was not `YYYY-MM`.
    InvalidMonth(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EndBeforeStart => write!(f, "end time is before start time"),
            Self::NegativeAmount => write!(f, "amount must not be negative"),
            Self::Overflow => write!(f, "amount is too large"),
            Self::InvalidTransition { from, to } => {
                write!(f, "cannot change invoice status from {from:?} to {to:?}")
            }
            Self::WrongBillingType { expected, actual } => write!(
                f,
                "project bills as {actual:?}, but this action needs {expected:?}"
            ),
            Self::NothingToInvoice => write!(f, "there is nothing unbilled to invoice"),
            Self::EntryLocked(id) => write!(f, "time entry {id} is already invoiced"),
            Self::MilestoneLocked(id) => {
                write!(
                    f,
                    "milestone {id} is already invoiced and cannot change price"
                )
            }
            Self::InvalidDate(s) => write!(f, "not a YYYY-MM-DD date: {s}"),
            Self::InvalidMonth(s) => write!(f, "not a YYYY-MM month: {s}"),
        }
    }
}

impl std::error::Error for DomainError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: Id,
    pub client_id: Id,
    pub name: String,
    pub billing: BillingType,
    pub hourly_rate_cents: i64,
    pub status: ProjectStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeEntry {
    pub id: Id,
    pub project_id: Id,
    pub description: String,
    pub start_at: i64,
    /// `None` while the timer is running.
    pub end_at: Option<i64>,
    pub billable: bool,
    /// Set once the entry is included in an invoice. Used as the "invoiced" marker.
    pub invoice_id: Option<Id>,
    /// Snapshotted `invoice_lines.amount_cents` when invoiced, so later project
    /// rate changes do not alter recorded billed totals.
    pub billed_cents: Option<i64>,
}

impl TimeEntry {
    pub fn is_running(&self) -> bool {
        self.end_at.is_none()
    }

    pub fn is_invoiced(&self) -> bool {
        self.invoice_id.is_some()
    }

    /// Duration in seconds, or `None` if the timer is still running.
    pub fn duration_seconds(&self) -> Option<i64> {
        self.end_at.map(|end| end - self.start_at)
    }

    /// Returns an error if the entry may not be edited because it is already invoiced.
    pub fn ensure_editable(&self) -> Result<(), DomainError> {
        if self.is_invoiced() {
            Err(DomainError::EntryLocked(self.id))
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Milestone {
    pub id: Id,
    pub project_id: Id,
    pub name: String,
    pub amount_cents: i64,
    pub invoice_id: Option<Id>,
    /// Unix seconds when the milestone was marked delivered. Required before invoicing.
    pub delivered_at: Option<i64>,
}

impl Milestone {
    pub fn is_invoiced(&self) -> bool {
        self.invoice_id.is_some()
    }

    pub fn is_delivered(&self) -> bool {
        self.delivered_at.is_some()
    }

    /// Returns an error if the price may not change because the milestone is invoiced.
    pub fn ensure_amount_editable(&self) -> Result<(), DomainError> {
        if self.is_invoiced() {
            Err(DomainError::MilestoneLocked(self.id))
        } else {
            Ok(())
        }
    }
}

/// Where an invoice line came from. Used to prevent billing the same source twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineSource {
    TimeEntry(Id),
    Milestone(Id),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceLine {
    pub source: LineSource,
    pub description: String,
    /// Present for hourly lines.
    pub quantity_seconds: Option<i64>,
    pub amount_cents: i64,
}

/// Amount for `seconds` at `rate_cents_per_hour`, rounded half-up to the cent.
pub fn amount_for_seconds(seconds: i64, rate_cents_per_hour: i64) -> Result<i64, DomainError> {
    if seconds < 0 || rate_cents_per_hour < 0 {
        return Err(DomainError::NegativeAmount);
    }
    let product = seconds
        .checked_mul(rate_cents_per_hour)
        .ok_or(DomainError::Overflow)?;
    // Add half of the divisor (3600 / 2) before dividing to round half-up.
    product
        .checked_add(1800)
        .map(|with_half| with_half / 3600)
        .ok_or(DomainError::Overflow)
}

/// Seconds between two Unix timestamps. Rejects an end before the start.
pub fn elapsed_seconds(start_at: i64, end_at: i64) -> Result<i64, DomainError> {
    if end_at < start_at {
        Err(DomainError::EndBeforeStart)
    } else {
        Ok(end_at - start_at)
    }
}

/// Lines for an hourly project: one per stopped, billable, uninvoiced entry.
/// When `month` is `Some("YYYY-MM")`, only entries whose local start month matches
/// are included. Running entries are skipped because their length is not known yet.
pub fn hourly_invoice_lines_for_month(
    project: &Project,
    entries: &[TimeEntry],
    month: Option<&str>,
) -> Result<Vec<InvoiceLine>, DomainError> {
    require_billing(project, BillingType::Hourly)?;
    if let Some(month) = month {
        validate_month(month)?;
    }

    let mut lines = Vec::new();
    for entry in entries {
        if entry.project_id != project.id
            || !entry.billable
            || entry.is_invoiced()
            || entry.is_running()
        {
            continue;
        }
        if let Some(month) = month
            && local_month_from_unix(entry.start_at) != month
        {
            continue;
        }
        let seconds = entry.duration_seconds().unwrap_or(0);
        lines.push(InvoiceLine {
            source: LineSource::TimeEntry(entry.id),
            description: entry.description.clone(),
            quantity_seconds: Some(seconds),
            amount_cents: amount_for_seconds(seconds, project.hourly_rate_cents)?,
        });
    }

    if lines.is_empty() {
        Err(DomainError::NothingToInvoice)
    } else {
        Ok(lines)
    }
}

/// Lines for an hourly project across all unbilled entries.
/// Kept for domain callers and unit tests; the app invokes `hourly_invoice_lines_for_month`.
#[allow(dead_code)]
pub fn hourly_invoice_lines(
    project: &Project,
    entries: &[TimeEntry],
) -> Result<Vec<InvoiceLine>, DomainError> {
    hourly_invoice_lines_for_month(project, entries, None)
}

/// Lines for a fixed-price project: one per delivered, uninvoiced milestone.
/// When `month` is `Some("YYYY-MM")`, only milestones delivered in that local
/// calendar month are included. Undelivered milestones are skipped.
pub fn milestone_invoice_lines_for_month(
    project: &Project,
    milestones: &[Milestone],
    month: Option<&str>,
) -> Result<Vec<InvoiceLine>, DomainError> {
    require_billing(project, BillingType::FixedPrice)?;
    if let Some(month) = month {
        validate_month(month)?;
    }

    let lines: Vec<InvoiceLine> = milestones
        .iter()
        .filter(|m| {
            m.project_id == project.id
                && m.is_delivered()
                && !m.is_invoiced()
                && month.is_none_or(|target| {
                    m.delivered_at
                        .is_some_and(|ts| local_month_from_unix(ts) == target)
                })
        })
        .map(|m| InvoiceLine {
            source: LineSource::Milestone(m.id),
            description: m.name.clone(),
            quantity_seconds: None,
            amount_cents: m.amount_cents,
        })
        .collect();

    if lines.is_empty() {
        Err(DomainError::NothingToInvoice)
    } else {
        Ok(lines)
    }
}

/// Lines for a fixed-price project across all delivered, uninvoiced milestones.
/// Kept for domain callers and unit tests; the app invokes `milestone_invoice_lines_for_month`.
#[allow(dead_code)]
pub fn milestone_invoice_lines(
    project: &Project,
    milestones: &[Milestone],
) -> Result<Vec<InvoiceLine>, DomainError> {
    milestone_invoice_lines_for_month(project, milestones, None)
}

/// Sum of line amounts, with overflow checking.
pub fn invoice_total(lines: &[InvoiceLine]) -> Result<i64, DomainError> {
    lines.iter().try_fold(0i64, |acc, line| {
        acc.checked_add(line.amount_cents)
            .ok_or(DomainError::Overflow)
    })
}

/// Allowed status changes: draft → sent → paid. Nothing moves backwards.
pub fn transition(from: InvoiceStatus, to: InvoiceStatus) -> Result<InvoiceStatus, DomainError> {
    use InvoiceStatus::*;
    match (from, to) {
        (Draft, Sent) | (Sent, Paid) => Ok(to),
        _ => Err(DomainError::InvalidTransition { from, to }),
    }
}

/// Date for a Unix timestamp as `YYYY-MM-DD` in UTC.
/// Uses Howard Hinnant's civil-from-days algorithm, so no date crate is needed.
pub fn iso_date_from_unix(secs: i64) -> String {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Converts a valid `YYYY-MM-DD` date to UTC Unix seconds at midnight.
/// Kept for UTC fixtures; production display uses the local variant below.
#[allow(dead_code)]
pub fn iso_date_to_unix_seconds(date: &str) -> Result<i64, DomainError> {
    days_from_civil(date)?
        .checked_mul(86_400)
        .ok_or(DomainError::Overflow)
}

/// Date for a Unix timestamp as `YYYY-MM-DD` in the system local timezone.
/// Storage stays UTC; this is display only.
pub fn local_date_from_unix(secs: i64) -> String {
    if let Some(local) = Local.timestamp_opt(secs, 0).single() {
        format!(
            "{:04}-{:02}-{:02}",
            local.year(),
            local.month(),
            local.day()
        )
    } else {
        // ponytail: out-of-range for chrono (far future/past) falls back to UTC.
        iso_date_from_unix(secs)
    }
}

/// Calendar month for a Unix timestamp as `YYYY-MM` in the system local timezone.
pub fn local_month_from_unix(secs: i64) -> String {
    if let Some(local) = Local.timestamp_opt(secs, 0).single() {
        format!("{:04}-{:02}", local.year(), local.month())
    } else {
        iso_date_from_unix(secs)[..7].to_string()
    }
}

/// Validates a `YYYY-MM` month string.
pub fn validate_month(month: &str) -> Result<(), DomainError> {
    let bytes = month.as_bytes();
    if bytes.len() != 7
        || bytes[4] != b'-'
        || !bytes[0..4].iter().all(|byte| byte.is_ascii_digit())
        || !bytes[5..7].iter().all(|byte| byte.is_ascii_digit())
    {
        return Err(DomainError::InvalidMonth(month.to_string()));
    }
    let m: u32 = month[5..7]
        .parse()
        .map_err(|_| DomainError::InvalidMonth(month.to_string()))?;
    if !(1..=12).contains(&m) {
        return Err(DomainError::InvalidMonth(month.to_string()));
    }
    Ok(())
}

/// Formats a `YYYY-MM` key as `"Nov 2026"` (`short = true`) or `"November 2026"`.
/// Falls back to `month` unchanged if not `YYYY-MM`.
pub fn format_month_label(month: &str, short: bool) -> String {
    const SHORT_MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const LONG_MONTHS: [&str; 12] = [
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
    if validate_month(month).is_err() {
        return month.to_string();
    }
    let month_idx = month[5..7].parse::<usize>().unwrap_or(1).saturating_sub(1);
    let name = if short {
        SHORT_MONTHS[month_idx]
    } else {
        LONG_MONTHS[month_idx]
    };
    format!("{name} {}", &month[0..4])
}

/// Start of the local calendar day containing `secs`, as UTC Unix seconds.
/// Falls back to UTC midnight when the local conversion fails.
pub fn local_day_start_unix(secs: i64) -> i64 {
    if let Some(local) = Local.timestamp_opt(secs, 0).single() {
        let midnight = local.date_naive().and_hms_opt(0, 0, 0).expect("midnight exists");
        if let Some(start) = Local.from_local_datetime(&midnight).earliest() {
            return start.timestamp();
        }
        // Gap (midnight skipped by a DST jump): shift forward until valid.
        // ponytail: linear scan, at most a day, only on exotic zones.
        let mut probe = midnight;
        for _ in 0..25 {
            probe += chrono::Duration::hours(1);
            if let Some(start) = Local.from_local_datetime(&probe).earliest() {
                return start.timestamp();
            }
        }
    }
    secs.div_euclid(86_400) * 86_400
}

/// Start of the local day after `day_start` (handles 23/25h DST days).
pub fn local_next_day_start_unix(day_start: i64) -> i64 {
    if let Some(local) = Local.timestamp_opt(day_start, 0).single() {
        let next = (local.date_naive() + chrono::Days::new(1))
            .and_hms_opt(0, 0, 0)
            .expect("midnight exists");
        if let Some(start) = Local.from_local_datetime(&next).earliest() {
            return start.timestamp();
        }
    }
    day_start.saturating_add(86_400)
}

/// Start of the local day `days_back` days before the day containing `now`.
pub fn local_day_start_n_days_ago(now: i64, days_back: u64) -> i64 {
    if let Some(local) = Local.timestamp_opt(now, 0).single() {
        let target = (local.date_naive() - chrono::Days::new(days_back))
            .and_hms_opt(0, 0, 0)
            .expect("midnight exists");
        if let Some(start) = Local.from_local_datetime(&target).earliest() {
            return start.timestamp();
        }
    }
    local_day_start_unix(now).saturating_sub(days_back as i64 * 86_400)
}

/// Time as `HH:MM` in the system local timezone. Storage stays UTC.
pub fn format_local_hm(secs: i64) -> String {
    if let Some(local) = Local.timestamp_opt(secs, 0).single() {
        format!("{:02}:{:02}", local.hour(), local.minute())
    } else {
        let s = secs.rem_euclid(86_400);
        format!("{:02}:{:02}", s / 3_600, (s % 3_600) / 60)
    }
}

/// Time for editing as `HH:MM` (or `HH:MM:SS` when seconds are non-zero),
/// in the system local timezone.
pub fn format_local_edit_time(secs: i64) -> String {
    if let Some(local) = Local.timestamp_opt(secs, 0).single() {
        if local.second() == 0 {
            format!("{:02}:{:02}", local.hour(), local.minute())
        } else {
            format!(
                "{:02}:{:02}:{:02}",
                local.hour(),
                local.minute(),
                local.second()
            )
        }
    } else {
        let hm = format_local_hm(secs);
        let s = secs.rem_euclid(60);
        if s == 0 {
            hm
        } else {
            format!("{hm}:{s:02}")
        }
    }
}

const MAX_DURATION_SECONDS: i64 = 100_000 * 3_600;
const DURATION_FORMAT_HINT: &str =
    "Duration must use units (e.g. 1h 30m, 45m, 1.5h) or H:MM[:SS] (e.g. 1:30).";

/// Formats a non-negative duration in seconds for editing (e.g. `1h 30m`,
/// `45m`, `35s`). Round-trips losslessly through `parse_duration_seconds`.
pub fn format_edit_duration(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let hours = seconds / 3_600;
    let minutes = (seconds % 3_600) / 60;
    let secs = seconds % 60;
    let mut parts = Vec::new();
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if minutes > 0 {
        parts.push(format!("{minutes}m"));
    }
    if secs > 0 {
        parts.push(format!("{secs}s"));
    }
    if parts.is_empty() {
        "0m".to_string()
    } else {
        parts.join(" ")
    }
}

fn parse_colon_duration(trimmed: &str) -> Result<i64, String> {
    let parts: Vec<&str> = trimmed.split(':').collect();
    let (h, m, s) = match parts.as_slice() {
        [h, m] => (h, m, None),
        [h, m, s] => (h, m, Some(s)),
        _ => return Err(DURATION_FORMAT_HINT.to_string()),
    };
    let parse_whole = |part: &str| -> Result<i64, String> {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return Err("Duration in H:MM[:SS] format must use whole numbers.".to_string());
        }
        part.parse::<i64>()
            .map_err(|_| "Duration is too large.".to_string())
    };
    let hours = parse_whole(h)?;
    let minutes = parse_whole(m)?;
    let seconds = match s {
        Some(sec) => parse_whole(sec)?,
        None => 0,
    };
    if !(0..=59).contains(&minutes) || !(0..=59).contains(&seconds) {
        return Err("Minutes and seconds in H:MM[:SS] must be between 00 and 59.".to_string());
    }
    hours
        .checked_mul(3_600)
        .and_then(|v| v.checked_add(minutes * 60))
        .and_then(|v| v.checked_add(seconds))
        .filter(|v| *v <= MAX_DURATION_SECONDS)
        .ok_or_else(|| "Duration is too large.".to_string())
}

/// Parses a human-entered duration (`1h 30m`, `45m`, `1.5h`, `35s`, or
/// `H:MM[:SS]`) into non-negative whole seconds.
pub fn parse_duration_seconds(input: &str) -> Result<i64, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Duration cannot be empty (e.g. 1h 30m, 45m, or 1:30).".to_string());
    }
    if trimmed.contains(':') {
        return parse_colon_duration(trimmed);
    }

    let bytes = trimmed.as_bytes();
    let mut i = 0;
    let mut total: i64 = 0;
    let mut seen = [false; 3];
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let num_start = i;
        let mut dots = 0;
        let mut digits = 0;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
            if bytes[i] == b'.' {
                dots += 1;
            } else {
                digits += 1;
            }
            i += 1;
        }
        if digits == 0 || dots > 1 {
            return Err(DURATION_FORMAT_HINT.to_string());
        }
        let num_str = &trimmed[num_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            return Err(
                "Include a unit after the number (e.g. 1h, 30m, 1.5h) or use H:MM (e.g. 1:30)."
                    .to_string(),
            );
        }
        let (unit_idx, unit_secs) = match bytes[i].to_ascii_lowercase() {
            b'h' => (0, 3_600_f64),
            b'm' => (1, 60_f64),
            b's' => (2, 1_f64),
            _ => return Err(DURATION_FORMAT_HINT.to_string()),
        };
        i += 1;
        if seen[unit_idx] {
            return Err("Each duration unit (h, m, s) can appear at most once.".to_string());
        }
        seen[unit_idx] = true;
        if i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !bytes[i].is_ascii_digit()
            && bytes[i] != b'.'
        {
            return Err(DURATION_FORMAT_HINT.to_string());
        }
        let value: f64 = num_str
            .parse()
            .map_err(|_| "Invalid number in duration.".to_string())?;
        let secs_f = value * unit_secs;
        if !secs_f.is_finite() || secs_f > MAX_DURATION_SECONDS as f64 {
            return Err("Duration is too large.".to_string());
        }
        let secs = secs_f.round() as i64;
        total = total
            .checked_add(secs)
            .filter(|v| *v <= MAX_DURATION_SECONDS)
            .ok_or_else(|| "Duration is too large.".to_string())?;
    }
    Ok(total)
}

/// Converts a `YYYY-MM-DD` date plus `HH:MM`/`HH:MM:SS` in the system local
/// timezone to UTC Unix seconds for storage.
pub fn local_datetime_to_unix(date: &str, time: &str) -> Result<i64, DomainError> {
    let bad_date = || DomainError::InvalidDate(date.to_string());
    let bad_time = || DomainError::InvalidDate(format!("{date} {time}"));
    days_from_civil(date)?;
    let parts: Vec<i64> = time
        .trim()
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| bad_time())?;
    let (hour, minute, second) = match parts.as_slice() {
        [h, m] => (*h, *m, 0),
        [h, m, s] => (*h, *m, *s),
        _ => return Err(bad_time()),
    };
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=59).contains(&second) {
        return Err(bad_time());
    }
    let year: i32 = date[0..4].parse().map_err(|_| bad_date())?;
    let month: u32 = date[5..7].parse().map_err(|_| bad_date())?;
    let day: u32 = date[8..10].parse().map_err(|_| bad_date())?;
    let naive = chrono::NaiveDate::from_ymd_opt(year, month, day)
        .and_then(|d| d.and_hms_opt(hour as u32, minute as u32, second as u32))
        .ok_or_else(bad_date)?;
    Local
        .from_local_datetime(&naive)
        .earliest()
        .map(|dt| dt.timestamp())
        .ok_or_else(bad_time)
}

/// Adds `days` to a valid `YYYY-MM-DD` date and returns the result in the same format.
/// Uses Hinnant's days-from-civil, so no date crate is needed.
pub fn add_days(date: &str, days: i64) -> Result<String, DomainError> {
    let bad = || DomainError::InvalidDate(date.to_string());
    let target = days_from_civil(date)?
        .checked_add(days)
        .ok_or(DomainError::Overflow)?;
    let seconds = target.checked_mul(86_400).ok_or(DomainError::Overflow)?;
    let result = iso_date_from_unix(seconds);
    if result.len() != 10 {
        return Err(bad());
    }
    Ok(result)
}

/// Parses and validates a Gregorian `YYYY-MM-DD` date, returning days since 1970-01-01.
fn days_from_civil(date: &str) -> Result<i64, DomainError> {
    let bad = || DomainError::InvalidDate(date.to_string());
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[0..4].iter().all(|byte| byte.is_ascii_digit())
        || !bytes[5..7].iter().all(|byte| byte.is_ascii_digit())
        || !bytes[8..10].iter().all(|byte| byte.is_ascii_digit())
    {
        return Err(bad());
    }
    let year = date[0..4].parse::<i64>().map_err(|_| bad())?;
    let month = date[5..7].parse::<i64>().map_err(|_| bad())?;
    let day = date[8..10].parse::<i64>().map_err(|_| bad())?;
    if !(1..=12).contains(&month) {
        return Err(bad());
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=days_in_month).contains(&day) {
        return Err(bad());
    }

    let adjusted_year = if month <= 2 { year - 1 } else { year };
    let era = adjusted_year.div_euclid(400);
    let year_of_era = adjusted_year - era * 400;
    let adjusted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Ok(era * 146_097 + day_of_era - 719_468)
}

/// Overdue means sent and past due. Due today is not overdue.
/// Both dates are `YYYY-MM-DD`, so string comparison orders them correctly.
/// Test-only in the binary (covered by `overdue_only_when_sent_and_past_due`);
/// allowed dead in non-test builds to keep `cargo check` clean.
#[allow(dead_code)]
pub fn is_overdue(status: InvoiceStatus, due_date: &str, today: &str) -> bool {
    status == InvoiceStatus::Sent && due_date < today
}

fn require_billing(project: &Project, expected: BillingType) -> Result<(), DomainError> {
    if project.billing == expected {
        Ok(())
    } else {
        Err(DomainError::WrongBillingType {
            expected,
            actual: project.billing,
        })
    }
}

/// Cross-project totals behind the Time page header: what was tracked today,
/// what was tracked in the last 7 days, and lifetime unbilled work.
///
/// `now` is Unix seconds (UTC storage). Days are system-local calendar days,
/// so the summary matches the local timestamps shown in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeSummary {
    pub today_seconds: i64,
    pub week_seconds: i64,
    pub unbilled_seconds: i64,
    pub unbilled_cents: i64,
    pub billed_seconds: i64,
    pub billed_cents: i64,
}

impl TimeSummary {
    pub fn summarize(
        entries: &[TimeEntry],
        projects: &[Project],
        now: i64,
    ) -> Result<Self, DomainError> {
        let today_start = local_day_start_unix(now);
        let today_end = local_next_day_start_unix(today_start);
        if today_end <= today_start {
            return Err(DomainError::Overflow);
        }
        let week_start = local_day_start_n_days_ago(now, 6);
        let mut summary = Self::default();
        for entry in entries {
            let end_at = match entry.end_at {
                Some(end) => end,
                // A running timer counts toward today/week while its length is
                // still unknown for billing.
                None => now.max(entry.start_at),
            };
            if end_at < entry.start_at {
                continue;
            }
            summary.week_seconds = summary
                .week_seconds
                .saturating_add(end_at.saturating_sub(entry.start_at.max(week_start)).max(0));
            summary.today_seconds = summary.today_seconds.saturating_add(
                end_at
                    .min(today_end)
                    .saturating_sub(entry.start_at.max(today_start))
                    .max(0),
            );

            // Billing split (Bonsai pattern: Unbilled vs Billed lifetime).
            // Today/Week above include everything; here only stopped, billable,
            // hourly entries count toward an amount.
            if !entry.billable || entry.is_running() {
                continue;
            }
            let Some(project) = projects.iter().find(|p| p.id == entry.project_id) else {
                continue;
            };
            if project.billing != BillingType::Hourly {
                continue;
            }
            let Some(stopped) = entry.duration_seconds() else {
                continue;
            };
            if entry.is_invoiced() {
                let amount = match entry.billed_cents {
                    Some(cents) => cents,
                    None => amount_for_seconds(stopped, project.hourly_rate_cents)?,
                };
                summary.billed_seconds = summary.billed_seconds.saturating_add(stopped);
                summary.billed_cents = summary
                    .billed_cents
                    .checked_add(amount)
                    .ok_or(DomainError::Overflow)?;
            } else {
                let amount = amount_for_seconds(stopped, project.hourly_rate_cents)?;
                summary.unbilled_seconds = summary.unbilled_seconds.saturating_add(stopped);
                summary.unbilled_cents = summary
                    .unbilled_cents
                    .checked_add(amount)
                    .ok_or(DomainError::Overflow)?;
            }
        }
        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(billing: BillingType, rate: i64) -> Project {
        Project {
            id: 1,
            client_id: 1,
            name: "Site".into(),
            billing,
            hourly_rate_cents: rate,
            status: ProjectStatus::Active,
        }
    }

    fn entry(id: Id, start: i64, end: Option<i64>) -> TimeEntry {
        TimeEntry {
            id,
            project_id: 1,
            description: format!("entry {id}"),
            start_at: start,
            end_at: end,
            billable: true,
            invoice_id: None,
            billed_cents: None,
        }
    }

    #[test]
    fn one_hour_is_exactly_the_rate() {
        assert_eq!(amount_for_seconds(3600, 10_000), Ok(10_000));
    }

    #[test]
    fn half_cent_rounds_up() {
        // 30 minutes at 100.01 per hour is 50.005, which rounds to 50.01.
        assert_eq!(amount_for_seconds(1800, 10_001), Ok(5_001));
    }

    #[test]
    fn partial_hours_are_exact() {
        // 90 seconds at 90.00 per hour is 2.25.
        assert_eq!(amount_for_seconds(90, 9_000), Ok(225));
    }

    #[test]
    fn zero_is_zero() {
        assert_eq!(amount_for_seconds(0, 9_000), Ok(0));
    }

    #[test]
    fn negative_inputs_are_rejected() {
        assert_eq!(
            amount_for_seconds(-1, 100),
            Err(DomainError::NegativeAmount)
        );
        assert_eq!(
            amount_for_seconds(1, -100),
            Err(DomainError::NegativeAmount)
        );
    }

    #[test]
    fn overflow_is_reported_not_wrapped() {
        assert_eq!(amount_for_seconds(i64::MAX, 2), Err(DomainError::Overflow));
    }

    #[test]
    fn elapsed_rejects_end_before_start() {
        assert_eq!(elapsed_seconds(100, 50), Err(DomainError::EndBeforeStart));
        assert_eq!(elapsed_seconds(100, 160), Ok(60));
    }

    #[test]
    fn hourly_lines_skip_running_invoiced_and_non_billable() {
        let p = project(BillingType::Hourly, 5_000);
        let mut invoiced = entry(2, 0, Some(3600));
        invoiced.invoice_id = Some(9);
        let mut non_billable = entry(3, 0, Some(3600));
        non_billable.billable = false;
        let entries = vec![
            entry(1, 0, Some(3600)),
            invoiced,
            non_billable,
            entry(4, 0, None),
        ];

        let lines = hourly_invoice_lines(&p, &entries).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].source, LineSource::TimeEntry(1));
        assert_eq!(lines[0].amount_cents, 5_000);
        assert_eq!(lines[0].quantity_seconds, Some(3600));
    }

    #[test]
    fn hourly_lines_ignore_other_projects() {
        let p = project(BillingType::Hourly, 5_000);
        let mut other = entry(1, 0, Some(3600));
        other.project_id = 99;
        assert_eq!(
            hourly_invoice_lines(&p, &[other]),
            Err(DomainError::NothingToInvoice)
        );
    }

    #[test]
    fn empty_hourly_selection_is_an_error() {
        let p = project(BillingType::Hourly, 5_000);
        assert_eq!(
            hourly_invoice_lines(&p, &[]),
            Err(DomainError::NothingToInvoice)
        );
    }

    #[test]
    fn hourly_invoicing_refuses_fixed_price_projects() {
        let p = project(BillingType::FixedPrice, 5_000);
        assert_eq!(
            hourly_invoice_lines(&p, &[entry(1, 0, Some(3600))]),
            Err(DomainError::WrongBillingType {
                expected: BillingType::Hourly,
                actual: BillingType::FixedPrice,
            })
        );
    }

    #[test]
    fn milestone_lines_skip_invoiced() {
        let p = project(BillingType::FixedPrice, 0);
        let milestones = vec![
            Milestone {
                id: 1,
                project_id: 1,
                name: "Design".into(),
                amount_cents: 40_000,
                invoice_id: None,
                delivered_at: Some(100),
            },
            Milestone {
                id: 2,
                project_id: 1,
                name: "Build".into(),
                amount_cents: 60_000,
                invoice_id: Some(7),
                delivered_at: Some(100),
            },
        ];
        let lines = milestone_invoice_lines(&p, &milestones).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].source, LineSource::Milestone(1));
        assert_eq!(lines[0].quantity_seconds, None);
    }

    #[test]
    fn undelivered_milestones_are_not_invoiced() {
        let p = project(BillingType::FixedPrice, 0);
        let milestones = vec![Milestone {
            id: 1,
            project_id: 1,
            name: "Design".into(),
            amount_cents: 40_000,
            invoice_id: None,
            delivered_at: None,
        }];
        assert_eq!(
            milestone_invoice_lines(&p, &milestones),
            Err(DomainError::NothingToInvoice)
        );
    }

    #[test]
    fn invoiced_milestone_price_is_locked() {
        let mut m = Milestone {
            id: 3,
            project_id: 1,
            name: "Build".into(),
            amount_cents: 60_000,
            invoice_id: None,
            delivered_at: Some(100),
        };
        assert!(m.ensure_amount_editable().is_ok());
        m.invoice_id = Some(9);
        assert_eq!(
            m.ensure_amount_editable(),
            Err(DomainError::MilestoneLocked(3))
        );
    }

    #[test]
    fn unix_seconds_convert_to_iso_date() {
        assert_eq!(iso_date_from_unix(0), "1970-01-01");
        assert_eq!(iso_date_from_unix(86_399), "1970-01-01");
        assert_eq!(iso_date_from_unix(86_400), "1970-01-02");
        // 2000-02-29 00:00:00 UTC, a leap day.
        assert_eq!(iso_date_from_unix(951_782_400), "2000-02-29");
        // 2026-11-01 00:00:00 UTC.
        assert_eq!(iso_date_from_unix(1_793_491_200), "2026-11-01");
    }

    #[test]
    fn local_day_bounds_contain_their_timestamp_and_round_trip() {
        // Timezone-independent properties: the local day containing `now`
        // starts at or before `now` and the next day starts after `now`.
        for now in [0, 1_793_491_200, 1_704_067_200 + 9 * 3_600, 1_704_067_200 + 23 * 3_600] {
            let start = local_day_start_unix(now);
            let end = local_next_day_start_unix(start);
            assert!(start <= now && now < end, "now={now} start={start} end={end}");
            assert!(end - start == 82_800 || end - start == 86_400 || end - start == 90_000);
            // Local midnight round-trips through the date + time parser.
            let date = local_date_from_unix(now);
            let midnight = local_datetime_to_unix(&date, "00:00").unwrap();
            assert_eq!(midnight, local_day_start_unix(now));
        }
    }

    #[test]
    fn overdue_only_when_sent_and_past_due() {
        use InvoiceStatus::*;
        assert!(is_overdue(Sent, "2026-10-31", "2026-11-01"));
        // Due today is not overdue.
        assert!(!is_overdue(Sent, "2026-11-01", "2026-11-01"));
        assert!(!is_overdue(Sent, "2026-11-30", "2026-11-01"));
        // Drafts and paid invoices are never overdue.
        assert!(!is_overdue(Draft, "2026-10-31", "2026-11-01"));
        assert!(!is_overdue(Paid, "2026-10-31", "2026-11-01"));
    }

    #[test]
    fn milestone_invoicing_refuses_hourly_projects() {
        let p = project(BillingType::Hourly, 5_000);
        assert!(matches!(
            milestone_invoice_lines(&p, &[]),
            Err(DomainError::WrongBillingType { .. })
        ));
    }

    #[test]
    fn total_sums_lines() {
        let lines = vec![
            InvoiceLine {
                source: LineSource::TimeEntry(1),
                description: String::new(),
                quantity_seconds: Some(3600),
                amount_cents: 5_000,
            },
            InvoiceLine {
                source: LineSource::Milestone(2),
                description: String::new(),
                quantity_seconds: None,
                amount_cents: 12_345,
            },
        ];
        assert_eq!(invoice_total(&lines), Ok(17_345));
        assert_eq!(invoice_total(&[]), Ok(0));
    }

    #[test]
    fn add_days_handles_month_and_leap_boundaries() {
        assert_eq!(add_days("2026-11-01", 30).unwrap(), "2026-12-01");
        assert_eq!(add_days("2026-12-31", 1).unwrap(), "2027-01-01");
        assert_eq!(add_days("2024-02-28", 1).unwrap(), "2024-02-29");
        assert_eq!(add_days("2026-02-28", 1).unwrap(), "2026-03-01");
        assert_eq!(add_days("2026-11-01", 0).unwrap(), "2026-11-01");
        assert_eq!(add_days("2026-11-10", -9).unwrap(), "2026-11-01");
    }

    #[test]
    fn add_days_rejects_malformed_dates() {
        assert!(add_days("1 Nov 2026", 1).is_err());
        assert!(add_days("2026-13-01", 1).is_err());
        assert!(add_days("2026-11-00", 1).is_err());
        assert!(add_days("2026-02-31", 1).is_err());
        assert!(add_days("2025-02-29", 1).is_err());
        assert_eq!(add_days("2024-02-29", 1).unwrap(), "2024-03-01");
    }

    #[test]
    fn status_moves_forward_only() {
        use InvoiceStatus::*;
        assert_eq!(transition(Draft, Sent), Ok(Sent));
        assert_eq!(transition(Sent, Paid), Ok(Paid));
        assert!(transition(Draft, Paid).is_err());
        assert!(transition(Sent, Draft).is_err());
        assert!(transition(Paid, Sent).is_err());
        assert!(transition(Draft, Draft).is_err());
    }

    #[test]
    fn invoiced_entries_are_locked() {
        let mut e = entry(5, 0, Some(60));
        assert!(e.ensure_editable().is_ok());
        e.invoice_id = Some(1);
        assert_eq!(e.ensure_editable(), Err(DomainError::EntryLocked(5)));
    }

    #[test]
    fn time_summary_groups_today_week_and_unbilled_amount() {
        let midnight = local_datetime_to_unix("2024-03-04", "00:00").unwrap();
        let now = midnight + 9 * 3_600;
        let projects = vec![project(BillingType::Hourly, 10_000)];
        let mut unbilled_today = entry(1, now - 3_600, Some(now));
        unbilled_today.project_id = 1;
        let mut old = entry(2, now - 10 * 86_400, Some(now - 10 * 86_400 + 1_800));
        old.project_id = 1;
        let mut running = entry(3, now - 600, None);
        running.project_id = 1;
        let mut invoiced = entry(4, now - 7_200, Some(now - 3_600));
        invoiced.project_id = 1;
        invoiced.invoice_id = Some(9);

        let summary =
            TimeSummary::summarize(&[unbilled_today, old, running, invoiced], &projects, now)
                .unwrap();
        // Today: 1h stopped + 10m running + 1h invoiced. Week: same plus the
        // 30m entry from 10 days ago is excluded. Unbilled is lifetime: the
        // 1h entry from today plus the 30m entry from 10 days ago.
        assert_eq!(summary.today_seconds, 3_600 + 600 + 3_600);
        assert_eq!(summary.week_seconds, 3_600 + 600 + 3_600);
        // Unbilled: only the stopped, billable, uninvoiced hourly entries.
        assert_eq!(summary.unbilled_seconds, 3_600 + 1_800);
        assert_eq!(summary.unbilled_cents, 10_000 + 5_000);
        // Billed: stopped, billable, invoiced hourly entries (Bonsai split).
        assert_eq!(summary.billed_seconds, 3_600);
        assert_eq!(summary.billed_cents, 10_000);
    }

    #[test]
    fn time_summary_skips_non_billable_and_fixed_price() {
        let midnight = local_datetime_to_unix("2024-03-04", "00:00").unwrap();
        let now = midnight + 9 * 3_600;
        let mut fixed = project(BillingType::FixedPrice, 0);
        fixed.id = 2;
        let projects = vec![project(BillingType::Hourly, 10_000), fixed];
        let mut non_billable = entry(1, now - 3_600, Some(now));
        non_billable.project_id = 1;
        non_billable.billable = false;
        let mut fixed_entry = entry(2, now - 3_600, Some(now));
        fixed_entry.project_id = 2;

        let summary = TimeSummary::summarize(&[non_billable, fixed_entry], &projects, now).unwrap();
        assert_eq!(summary.today_seconds, 7_200);
        assert_eq!(summary.week_seconds, 7_200);
        assert_eq!(summary.unbilled_seconds, 0);
        assert_eq!(summary.unbilled_cents, 0);
        assert_eq!(summary.billed_seconds, 0);
        assert_eq!(summary.billed_cents, 0);
    }

    #[test]
    fn time_summary_splits_midnight_crossing_and_uses_snapshotted_billed_cents() {
        let midnight = local_datetime_to_unix("2024-03-04", "00:00").unwrap();
        let now = midnight + 1_800; // 00:30 today
        // Project rate updated to 200.00/hr after invoice was created at 100.00/hr.
        let projects = vec![project(BillingType::Hourly, 20_000)];
        let mut invoiced = entry(1, midnight - 7_200, Some(midnight - 3_600));
        invoiced.invoice_id = Some(5);
        invoiced.billed_cents = Some(10_000);
        // Running timer started 30m before midnight, now 30m after midnight.
        let running_overnight = entry(2, midnight - 1_800, None);

        // Stopped entry crossing week_start boundary: 30m before week_start, 30m inside.
        // ponytail: local week start (6 local days before today), not UTC midnight.
        let week_start = local_day_start_n_days_ago(now, 6);
        let week_crossing = entry(3, week_start - 1_800, Some(week_start + 1_800));

        let summary = TimeSummary::summarize(
            &[invoiced, running_overnight, week_crossing],
            &projects,
            now,
        )
        .unwrap();
        assert_eq!(summary.today_seconds, 1_800);
        assert_eq!(summary.week_seconds, 3_600 + 3_600 + 1_800);
        assert_eq!(summary.billed_seconds, 3_600);
        assert_eq!(summary.billed_cents, 10_000);
    }

    #[test]
    fn month_helpers_validate_extract_and_format() {
        assert!(validate_month("2026-01").is_ok());
        assert!(validate_month("2026-12").is_ok());
        assert_eq!(
            validate_month("2026-00"),
            Err(DomainError::InvalidMonth("2026-00".into()))
        );
        assert_eq!(
            validate_month("2026-13"),
            Err(DomainError::InvalidMonth("2026-13".into()))
        );
        assert_eq!(
            validate_month("2026-11-01"),
            Err(DomainError::InvalidMonth("2026-11-01".into()))
        );
        let nov_ts = local_datetime_to_unix("2026-11-15", "10:00").unwrap();
        assert_eq!(local_month_from_unix(nov_ts), "2026-11");
        assert_eq!(format_month_label("2026-11", true), "Nov 2026");
        assert_eq!(format_month_label("2026-11", false), "November 2026");
    }

    #[test]
    fn hourly_and_milestone_lines_filter_by_month() {
        let nov_start = local_datetime_to_unix("2026-11-30", "09:00").unwrap();
        let dec_start = local_datetime_to_unix("2026-12-01", "09:00").unwrap();
        let hourly = project(BillingType::Hourly, 10_000);
        let entries = vec![
            entry(1, nov_start, Some(nov_start + 3_600)),
            entry(2, dec_start, Some(dec_start + 1_800)),
        ];
        let nov_lines = hourly_invoice_lines_for_month(&hourly, &entries, Some("2026-11")).unwrap();
        assert_eq!(nov_lines.len(), 1);
        assert_eq!(nov_lines[0].source, LineSource::TimeEntry(1));
        assert_eq!(
            hourly_invoice_lines_for_month(&hourly, &entries, Some("2026-10")),
            Err(DomainError::NothingToInvoice)
        );
        assert_eq!(
            hourly_invoice_lines_for_month(&hourly, &entries, Some("bad")),
            Err(DomainError::InvalidMonth("bad".into()))
        );

        let fixed = project(BillingType::FixedPrice, 0);
        let milestones = vec![
            Milestone {
                id: 10,
                project_id: 1,
                name: "Nov phase".into(),
                amount_cents: 50_000,
                invoice_id: None,
                delivered_at: Some(nov_start),
            },
            Milestone {
                id: 11,
                project_id: 1,
                name: "Dec phase".into(),
                amount_cents: 70_000,
                invoice_id: None,
                delivered_at: Some(dec_start),
            },
        ];
        let dec_ms =
            milestone_invoice_lines_for_month(&fixed, &milestones, Some("2026-12")).unwrap();
        assert_eq!(dec_ms.len(), 1);
        assert_eq!(dec_ms[0].source, LineSource::Milestone(11));
    }

    #[test]
    fn duration_parsing_and_formatting_cover_units_colon_and_errors() {
        assert_eq!(parse_duration_seconds("1h 30m"), Ok(5_400));
        assert_eq!(parse_duration_seconds("1h30m15s"), Ok(5_415));
        assert_eq!(parse_duration_seconds("  2H  "), Ok(7_200));
        assert_eq!(parse_duration_seconds("45m"), Ok(2_700));
        assert_eq!(parse_duration_seconds("90m"), Ok(5_400));
        assert_eq!(parse_duration_seconds("35s"), Ok(35));
        assert_eq!(parse_duration_seconds("1.5h"), Ok(5_400));
        assert_eq!(parse_duration_seconds(".25h"), Ok(900));
        assert_eq!(parse_duration_seconds("1.5m"), Ok(90));
        assert_eq!(parse_duration_seconds("0m"), Ok(0));
        assert_eq!(parse_duration_seconds("1:30"), Ok(5_400));
        assert_eq!(parse_duration_seconds("0:45"), Ok(2_700));
        assert_eq!(parse_duration_seconds("0:00:35"), Ok(35));
        assert_eq!(parse_duration_seconds("25:00"), Ok(90_000));

        for s in [0, 35, 90, 1_800, 3_600, 5_400, 3_605, 3_665] {
            let formatted = format_edit_duration(s);
            assert_eq!(parse_duration_seconds(&formatted), Ok(s), "failed for {s}: {formatted}");
        }
        assert_eq!(format_edit_duration(0), "0m");
        assert_eq!(format_edit_duration(35), "35s");
        assert_eq!(format_edit_duration(3_600), "1h");
        assert_eq!(format_edit_duration(5_400), "1h 30m");

        assert!(parse_duration_seconds("").is_err());
        assert!(parse_duration_seconds("   ").is_err());
        assert!(parse_duration_seconds("-30m").is_err());
        assert!(parse_duration_seconds("45").is_err());
        assert!(parse_duration_seconds("1.5").is_err());
        assert!(parse_duration_seconds("1h 2h").is_err());
        assert!(parse_duration_seconds("1hours").is_err());
        assert!(parse_duration_seconds("1:60").is_err());
        assert!(parse_duration_seconds("1:30:75").is_err());
        assert!(parse_duration_seconds("1::30").is_err());
        assert!(parse_duration_seconds("100001h").is_err());
    }
}
