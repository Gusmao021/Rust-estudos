pub enum ResultadoOperacao {
    Ok,
    ValorInvalido,
    SaldoInsuficiente { faltam: i64 },
    ContaNaoEncontrada(u32),
    MesmaConta(),
}

impl ResultadoOperacao {
    pub fn mensagem(&self) -> String {
        match self {
            ResultadoOperacao::Ok => String::from("OK"),
            ResultadoOperacao::ValorInvalido => format!("Valor Invalido"),
            ResultadoOperacao::SaldoInsuficiente { faltam } => format!(
                "Saldo da conta insuficiente, faltam R$ {}",
                formatar_reais(*faltam)
            ),
            ResultadoOperacao::ContaNaoEncontrada(numero) => {
                format!("Conta: {numero} não encontrada")
            }
            ResultadoOperacao::MesmaConta() => {
                format!("Não é possivel enviar o dinheiro da conta para a propria conta")
            }
        }
    }
}

pub fn formatar_reais(centavos: i64) -> String {
    let sinal = if centavos >= 0 { "" } else { "-" };
    let valor_inteiro = centavos.abs() / 100;
    let valor_centavos = centavos.abs() % 100;

    format!("{sinal}{valor_inteiro},{valor_centavos:02}")
}
