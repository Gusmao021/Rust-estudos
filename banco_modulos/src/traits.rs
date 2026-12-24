use crate::{resultado::{ErroOperacao, formatar_reais}, transacao::Transacao};
pub trait Resumo {
    fn resumo(&self) -> String;
}

impl Resumo for Transacao {
    fn resumo(&self) -> String {
        self.descrever()
    }
}

impl Resumo for ErroOperacao {
    fn resumo(&self) -> String {
        self.mensagem()
    }
}

impl Resumo for &str {
    fn resumo(&self) -> String {
        self.to_string()
    }
}

impl Resumo for i64 {
    fn resumo(&self) -> String {
        format!("R$ {}",formatar_reais(*self))
    }
}

pub fn imprimir_resumo(x: &impl Resumo) {
    println!("{}",x.resumo());
}