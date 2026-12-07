//! Horas e datas no fuso da cidade. A Open-Meteo devolve instantes Unix e o
//! deslocamento do fuso (`utc_offset_seconds`); somando os dois temos a hora
//! local da cidade, que pode não ser a do telefone.

pub const HOUR: i64 = 3600;
pub const DAY: i64 = 86_400;

const WEEKDAYS: [&str; 7] = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Dias inteiros desde 1970-01-01 na hora local da cidade.
fn local_days(time: i64, utc_offset: i64) -> i64 {
    (time + utc_offset).div_euclid(DAY)
}

/// "HH:mm" na hora local da cidade.
pub fn format_clock(time: i64, utc_offset: i64) -> String {
    let seconds = (time + utc_offset).rem_euclid(DAY);
    format!("{:02}:{:02}", seconds / HOUR, seconds % HOUR / 60)
}

/// 0 = domingo. 1970-01-01 foi uma quinta-feira.
pub fn find_weekday(time: i64, utc_offset: i64) -> usize {
    (local_days(time, utc_offset) + 4).rem_euclid(7) as usize
}

pub fn format_weekday(time: i64, utc_offset: i64) -> &'static str {
    WEEKDAYS[find_weekday(time, utc_offset)]
}

/// "6/12", como o telefone escreve dia e mês curtos.
pub fn format_day_month(time: i64, utc_offset: i64) -> String {
    let (_, month, day) = civil_from_days(local_days(time, utc_offset));
    format!("{day}/{month}")
}

/// (ano, mês, dia) de um número de dias desde 1970-01-01
/// (algoritmo "civil from days" de Howard Hinnant).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + match mp {
        0..=9 => 3,
        _ => -9,
    };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-12-06 16:45:02 em Campo Grande (UTC-4).
    const SUNDAY_AFTERNOON: i64 = 1_796_589_902;
    const CAMPO_GRANDE: i64 = -4 * HOUR;

    #[test]
    fn clock_in_the_city_time_zone() {
        assert_eq!(format_clock(SUNDAY_AFTERNOON, CAMPO_GRANDE), "16:45");
        assert_eq!(format_clock(SUNDAY_AFTERNOON, 0), "20:45");
        assert_eq!(format_clock(0, 0), "00:00");
        // Antes de 1970 o resto continua positivo.
        assert_eq!(format_clock(-60, 0), "23:59");
    }

    #[test]
    fn weekday_starts_on_sunday() {
        assert_eq!(find_weekday(0, 0), 4);
        assert_eq!(format_weekday(0, 0), "quinta");
        assert_eq!(find_weekday(SUNDAY_AFTERNOON, CAMPO_GRANDE), 0);
        assert_eq!(format_weekday(SUNDAY_AFTERNOON, CAMPO_GRANDE), "domingo");
        assert_eq!(format_weekday(SUNDAY_AFTERNOON + DAY, CAMPO_GRANDE), "segunda");
        assert_eq!(format_weekday(SUNDAY_AFTERNOON + 6 * DAY, CAMPO_GRANDE), "sábado");
    }

    #[test]
    fn offset_can_move_to_the_next_day() {
        // 20:45 UTC de domingo já é segunda 07:45 em Sydney (UTC+11).
        assert_eq!(format_weekday(SUNDAY_AFTERNOON, 11 * HOUR), "segunda");
        assert_eq!(format_day_month(SUNDAY_AFTERNOON, 11 * HOUR), "7/12");
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_793), (2026, 12, 6));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        // 2024 é bissexto.
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
        assert_eq!(format_day_month(SUNDAY_AFTERNOON, CAMPO_GRANDE), "6/12");
    }

    #[test]
    fn now_is_after_2025() {
        assert!(now() > 1_735_689_600);
    }
}
