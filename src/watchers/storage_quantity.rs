// Normalize non-negative Kubernetes storage quantities once per watcher update.
// Nanobytes preserve decimal and binary units without rounding through a float.
pub(super) fn storage_key(quantity: &str) -> Option<u128> {
    let quantity = quantity.strip_prefix('+').unwrap_or(quantity);
    let boundary = quantity
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(quantity.len());
    let (number, suffix) = quantity.split_at(boundary);
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    let digits = format!("{whole}{fraction}").parse::<u128>().ok()?;
    let (binary_shift, decimal_power) = match suffix {
        "Ki" => (10, 0),
        "Mi" => (20, 0),
        "Gi" => (30, 0),
        "Ti" => (40, 0),
        "Pi" => (50, 0),
        "Ei" => (60, 0),
        "n" => (0, -9),
        "u" => (0, -6),
        "m" => (0, -3),
        "" => (0, 0),
        "k" | "K" => (0, 3),
        "M" => (0, 6),
        "G" => (0, 9),
        "T" => (0, 12),
        "P" => (0, 15),
        "E" => (0, 18),
        _ => (0, suffix.strip_prefix(['e', 'E'])?.parse::<i32>().ok()?),
    };
    let scale = decimal_power
        .checked_add(9)?
        .checked_sub(fraction.len() as i32)?;
    let units = digits.checked_mul(1u128 << binary_shift)?;
    let factor = 10u128.checked_pow(scale.unsigned_abs())?;
    if scale < 0 {
        Some(units.div_ceil(factor))
    } else {
        units.checked_mul(factor)
    }
}

#[cfg(test)]
mod tests {
    use super::storage_key;

    #[test]
    fn compares_storage_in_mixed_units() {
        assert_eq!(storage_key("1Gi"), Some(1_073_741_824_000_000_000));
        assert_eq!(storage_key("1.5Gi"), storage_key("1536Mi"));
        assert_eq!(storage_key("1e9"), storage_key("1G"));
        assert_eq!(storage_key("1000m"), storage_key("1"));
        let mut sizes = ["2Gi", "10Gi", "1Gi", "900Mi", "1G", "1Ti"];
        sizes.sort_by_key(|size| storage_key(size).unwrap());
        assert_eq!(sizes, ["900Mi", "1G", "1Gi", "2Gi", "10Gi", "1Ti"]);
    }

    #[test]
    fn missing_or_invalid_storage_is_distinct_from_zero() {
        assert_eq!(storage_key("0"), Some(0));
        for value in ["", "-", "unknown", "1e999", "10GB"] {
            assert_eq!(storage_key(value), None);
        }
    }
}
