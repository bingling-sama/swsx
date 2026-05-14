use anyhow::{anyhow, Result};

pub fn parse_bytes(input: &str) -> Result<u64> {
    let trimmed = input.trim();
    let mut parts = trimmed.split_whitespace();
    let number = parts
        .next()
        .ok_or_else(|| anyhow!("missing byte value"))?
        .replace(',', "");
    let unit = parts.next().unwrap_or("B");
    let value: f64 = number.parse()?;
    let multiplier = match unit {
        "B" | "byte" | "bytes" => 1_f64,
        "KB" => 1_000_f64,
        "MB" => 1_000_000_f64,
        "GB" => 1_000_000_000_f64,
        "KiB" => 1024_f64,
        "MiB" => 1024_f64.powi(2),
        "GiB" => 1024_f64.powi(3),
        _ => return Err(anyhow!("unsupported byte unit: {unit}")),
    };
    Ok((value * multiplier).round() as u64)
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let value = bytes as f64;
    if value >= GIB {
        format!("{:.2} GiB", value / GIB)
    } else if value >= MIB {
        format!("{:.2} MiB", value / MIB)
    } else if value >= KIB {
        format!("{:.2} KiB", value / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_binary_units() {
        assert_eq!(parse_bytes("1 MiB").unwrap(), 1_048_576);
        assert_eq!(parse_bytes("1.5 GiB").unwrap(), 1_610_612_736);
    }

    #[test]
    fn parses_decimal_units() {
        assert_eq!(parse_bytes("2 MB").unwrap(), 2_000_000);
        assert_eq!(parse_bytes("1,024 KB").unwrap(), 1_024_000);
    }

    #[test]
    fn formats_large_values() {
        assert_eq!(format_bytes(1_048_576), "1.00 MiB");
        assert_eq!(format_bytes(838_690), "819.03 KiB");
        assert_eq!(format_bytes(614_198), "599.80 KiB");
        assert_eq!(format_bytes(512), "512 B");
    }
}
