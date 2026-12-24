pub fn timestamp_key(prefix: &str, month_first: bool) -> Option<u64> {
    let (inside, _) = prefix.strip_prefix('[')?.split_once(']')?;
    let (time, date) = inside.split_once(", ")?;
    let (hour, minute) = parse_time(time)?;
    let mut parts = date.split('/').map(|part| part.trim().parse::<u64>().ok());
    let (first, second, year) = (parts.next()??, parts.next()??, parts.next()??);
    let (day, month) = if month_first { (second, first) } else { (first, second) };
    Some((((year * 100 + month) * 100 + day) * 100 + hour) * 100 + minute)
}

fn parse_time(time: &str) -> Option<(u64, u64)> {
    let lower = time.to_lowercase();
    let digits: String = lower.chars().filter(|c| c.is_ascii_digit() || *c == ':').collect();
    let (hour, minute) = digits.split_once(':')?;
    let hour: u64 = hour.parse().ok()?;
    let is_pm = lower.contains('p');
    let is_am = lower.contains('a');
    let hour = match (is_am, is_pm) {
        (true, false) => hour % 12,
        (false, true) => hour % 12 + 12,
        _ => hour,
    };
    Some((hour, minute.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_brazilian_and_american_formats() {
        assert_eq!(timestamp_key("[21:42, 23/12/2026] Ana: ", false), Some(202612232142));
        assert_eq!(timestamp_key("[9:05 PM, 12/23/2026] Ana: ", true), Some(202612232105));
        assert_eq!(timestamp_key("[12:00 AM, 1/2/2027] Ana: ", true), Some(202701020000));
    }

    #[test]
    fn rejects_unknown_text() {
        assert_eq!(timestamp_key("", false), None);
        assert_eq!(timestamp_key("oi", false), None);
    }
}
