pub struct SizeText;

impl SizeText {
    const STEP: f64 = 1000.0;
    const UNITS: [&'static str; 5] = ["bytes", "KB", "MB", "GB", "TB"];

    pub fn of(bytes: u64) -> String {
        let last = Self::UNITS.len() - 1;
        let unit = (0..last)
            .find(|power| Self::scaled(bytes, *power) < Self::STEP)
            .unwrap_or(last);
        let text = format!("{:.1}", Self::scaled(bytes, unit));
        format!("{} {}", text.trim_end_matches(".0"), Self::UNITS[unit])
    }

    fn scaled(bytes: u64, power: usize) -> f64 {
        let power = i32::try_from(power).unwrap_or_default();
        bytes as f64 / Self::STEP.powi(power)
    }
}
