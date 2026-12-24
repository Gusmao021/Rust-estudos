use crate::resultado::formatar_reais;
#[derive(Debug)]
pub enum Transacao {
    Deposito(i64),
    Saque(i64),
    Transferencia { valor: i64, destino: u32 },
}

impl Transacao {
    pub fn descrever(&self) -> String {
        match self {
            Transacao::Deposito(valor) => format!("Depósito de R$ {}", formatar_reais(*valor)),
            Transacao::Saque(valor) => format!("Saque de R$ {}", formatar_reais(*valor)),
            Transacao::Transferencia { valor, destino } => {
                format!(
                    "Transferência de R$ {} para {destino}",
                    formatar_reais(*valor)
                )
            }
        }
    }

    pub fn efeito(&self) -> i64 {
        match self {
            Transacao::Deposito(valor) => *valor,
            Transacao::Saque(valor) => -*valor,
            Transacao::Transferencia { valor, destino } => -*valor,
        }
    }
}
