use crate::models::{FinanceData, TransactionType};

pub fn total_income(data: &FinanceData) -> f64 {
    data.transactions
        .iter()
        .filter(|t| matches!(t.kind, TransactionType::Income))
        .map(|t| t.amount)
        .sum()
}

pub fn total_expenses(data: &FinanceData) -> f64 {
    data.transactions
        .iter()
        .filter(|t| matches!(t.kind, TransactionType::Expense))
        .map(|t| t.amount)
        .sum()
}

pub fn balance(data: &FinanceData) -> f64 {
    total_income(data) - total_expenses(data)
}

pub fn savings_rate(data: &FinanceData) -> f64 {
    let income = total_income(data);

    if income <= 0.0 {
        return 0.0;
    }

    (balance(data) / income) * 100.0
}
