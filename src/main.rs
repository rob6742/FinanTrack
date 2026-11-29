mod finance;
mod models;
mod salary;
mod storage;

use iced::widget::{Column, button, column, container, row, scrollable, text, text_input};
use iced::{Element, Length, Theme};

use models::{FinanceData, Transaction, TransactionType};
use salary::Salary;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Dashboard,
    Transactions,
    Salary,
}

#[derive(Debug, Clone)]
enum Message {
    Navigate(Page),
    DescriptionChanged(String),
    AmountChanged(String),
    CategoryChanged(String),
    DateChanged(String),
    AddIncome,
    AddExpense,
    SalaryChanged(String),
    CalculateSalary,
}

struct App {
    data: FinanceData,
    page: Page,

    description: String,
    amount: String,
    category: String,
    date: String,

    salary_input: String,
    salary_result: Option<f64>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            data: storage::load(),
            page: Page::Dashboard,
            description: String::new(),
            amount: String::new(),
            category: String::new(),
            date: String::from("2026-11"),
            salary_input: String::new(),
            salary_result: None,
        }
    }
}

impl App {
    fn add_transaction(&mut self, kind: TransactionType) {
        let amount = self.amount.replace(',', ".").parse::<f64>();

        let Ok(amount) = amount else {
            return;
        };

        if amount <= 0.0 || !amount.is_finite() {
            return;
        }

        if self.description.trim().is_empty() {
            return;
        }

        self.data.transactions.push(Transaction {
            description: self.description.clone(),
            category: self.category.clone(),
            amount,
            kind,
            date: self.date.clone(),
        });

        let _ = storage::save(&self.data);

        self.description.clear();
        self.amount.clear();
        self.category.clear();
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Navigate(page) => self.page = page,

            Message::DescriptionChanged(value) => {
                self.description = value;
            }

            Message::AmountChanged(value) => {
                self.amount = value;
            }

            Message::CategoryChanged(value) => {
                self.category = value;
            }

            Message::DateChanged(value) => {
                self.date = value;
            }

            Message::AddIncome => {
                self.add_transaction(TransactionType::Income);
            }

            Message::AddExpense => {
                self.add_transaction(TransactionType::Expense);
            }

            Message::SalaryChanged(value) => {
                self.salary_input = value;
            }

            Message::CalculateSalary => {
                let gross = self.salary_input.replace(',', ".").parse::<f64>();

                if let Ok(gross) = gross {
                    if gross.is_finite() && gross >= 0.0 {
                        let salary = Salary {
                            gross,
                            inss: 0.0,
                            irrf: 0.0,
                            other_discounts: 0.0,
                        };

                        self.salary_result = Some(salary.net());
                    }
                }
            }
        }
    }

    fn navigation(&self) -> Element<'_, Message> {
        column![
            text("FINANTRACK").size(24),
            button("Dashboard")
                .on_press(Message::Navigate(Page::Dashboard))
                .width(Length::Fill),
            button("Movimentacoes")
                .on_press(Message::Navigate(Page::Transactions))
                .width(Length::Fill),
            button("Calculadora salarial")
                .on_press(Message::Navigate(Page::Salary))
                .width(Length::Fill),
        ]
        .spacing(16)
        .padding(20)
        .width(210)
        .into()
    }

    fn dashboard(&self) -> Element<'_, Message> {
        let income = finance::total_income(&self.data);
        let expenses = finance::total_expenses(&self.data);
        let balance = finance::balance(&self.data);
        let savings = finance::savings_rate(&self.data);

        let metrics = row![
            metric("Receitas", income),
            metric("Despesas", expenses),
            metric("Saldo", balance),
            container(
                column![
                    text("Economia").size(14),
                    text(format!("{:.1}%", savings)).size(25),
                ]
                .spacing(8)
            )
            .padding(15)
            .width(Length::Fill),
        ]
        .spacing(12);

        let recent = self.data.transactions.iter().rev().take(8).fold(
            Column::new().spacing(10),
            |list, transaction| {
                let symbol = match transaction.kind {
                    TransactionType::Income => "+",
                    TransactionType::Expense => "-",
                };

                list.push(row![
                    text(&transaction.description).width(Length::Fill),
                    text(format!("{} R$ {:.2}", symbol, transaction.amount)),
                ])
            },
        );

        column![
            text("Visao geral").size(30),
            text("Resumo financeiro"),
            metrics,
            text("Movimentacoes recentes").size(22),
            recent,
        ]
        .spacing(22)
        .padding(25)
        .into()
    }

    fn transactions(&self) -> Element<'_, Message> {
        let entries = self.data.transactions.iter().rev().fold(
            Column::new().spacing(12),
            |list, transaction| {
                list.push(row![
                    text(&transaction.description).width(Length::Fill),
                    text(&transaction.category).width(Length::Fill),
                    text(format!("R$ {:.2}", transaction.amount)),
                ])
            },
        );

        column![
            text("Movimentacoes").size(30),
            text_input("Descricao", &self.description).on_input(Message::DescriptionChanged),
            text_input("Valor (ex: 1500.50)", &self.amount).on_input(Message::AmountChanged),
            text_input("Categoria", &self.category).on_input(Message::CategoryChanged),
            text_input("Data (AAAA-MM)", &self.date).on_input(Message::DateChanged),
            row![
                button("Adicionar receita").on_press(Message::AddIncome),
                button("Adicionar despesa").on_press(Message::AddExpense),
            ]
            .spacing(12),
            text("Historico").size(22),
            entries,
        ]
        .spacing(16)
        .padding(25)
        .into()
    }

    fn salary_page(&self) -> Element<'_, Message> {
        column![
            text("Calculadora salarial").size(30),
            text("Informe seu salario bruto mensal."),
            text_input("Salario bruto", &self.salary_input).on_input(Message::SalaryChanged),
            button("Calcular").on_press(Message::CalculateSalary),
            match self.salary_result {
                Some(result) => {
                    text(format!("Salario estimado: R$ {:.2}", result))
                }
                None => text("Informe um valor para calcular."),
            },
            text(
                "Nesta versao, os descontos sao considerados zero. \
                 Configure INSS, IRRF e outros descontos para obter \
                 um calculo mais completo."
            )
            .size(13),
        ]
        .spacing(18)
        .padding(25)
        .into()
    }

    fn view(&self) -> Element<'_, Message> {
        let content: Element<'_, Message> = match self.page {
            Page::Dashboard => self.dashboard(),
            Page::Transactions => self.transactions(),
            Page::Salary => self.salary_page(),
        };

        row![self.navigation(), scrollable(content).height(Length::Fill),]
            .spacing(10)
            .into()
    }
}

fn metric(label: &str, value: f64) -> iced::widget::Container<'_, Message> {
    container(
        column![
            text(label).size(14),
            text(format!("R$ {:.2}", value)).size(23),
        ]
        .spacing(8),
    )
    .padding(15)
    .width(Length::Fill)
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("FinanTrack")
        .theme(|_: &App| Theme::Dark)
        .run()
}
