#[derive(Debug, Clone, Copy)]
pub struct Salary {
    pub gross: f64,
    pub inss: f64,
    pub irrf: f64,
    pub other_discounts: f64,
}

impl Salary {
    pub fn net(&self) -> f64 {
        (self.gross - self.inss - self.irrf - self.other_discounts).max(0.0)
    }

    pub fn hourly_rate(&self, monthly_hours: f64) -> f64 {
        if monthly_hours <= 0.0 {
            return 0.0;
        }

        self.gross / monthly_hours
    }

    pub fn overtime(&self, hours: f64, monthly_hours: f64, multiplier: f64) -> f64 {
        if monthly_hours <= 0.0 {
            return 0.0;
        }

        self.hourly_rate(monthly_hours) * hours.max(0.0) * multiplier.max(0.0)
    }

    pub fn thirteenth_salary(&self, months_worked: u32) -> f64 {
        self.gross * months_worked.min(12) as f64 / 12.0
    }
}
