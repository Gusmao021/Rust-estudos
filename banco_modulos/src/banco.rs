use crate::conta;
use crate::resultado::ResultadoOperacao::Ok;
use crate::transacao::Transacao;
use crate::{conta::Conta, resultado::ResultadoOperacao};
use std::collections::HashMap;
pub struct Banco {
    contas: HashMap<u32, Conta>,
    proximo_numero: u32,
}

impl Banco {
    pub fn new() -> Self {
        Self {
            contas: HashMap::new(),
            proximo_numero: 1,
        }
    }

    pub fn abrir_conta(&mut self, titular: &str) -> u32 {
        let numero = self.proximo_numero;
        let conta = Conta::new(titular, numero);
        self.contas.insert(numero, conta);
        self.proximo_numero += 1;
        numero
    }

    pub fn depositar(&mut self, numero: u32, valor: i64) -> ResultadoOperacao {
        let Some(conta) = self.contas.get_mut(&numero) else {
            return ResultadoOperacao::ContaNaoEncontrada(numero);
        };
        conta.aplicar(Transacao::Deposito(valor))
    }

    pub fn transferir(&mut self, origem: u32, destino: u32, valor: i64) -> ResultadoOperacao {
        if origem == destino {
            return ResultadoOperacao::MesmaConta();
        }

        if !self.contas.contains_key(&origem) {
            return ResultadoOperacao::ContaNaoEncontrada(origem);
        }

        if !self.contas.contains_key(&destino) {
            return ResultadoOperacao::ContaNaoEncontrada(destino);
        }

        let Some(conta_origem) = self.contas.get_mut(&origem) else {
            return ResultadoOperacao::ContaNaoEncontrada(origem);
        };
        match conta_origem.aplicar(Transacao::Transferencia { valor, destino }) {
            ResultadoOperacao::Ok => {}
            erro => return erro,
        }

        let Some(conta_destino) = self.contas.get_mut(&destino) else {
            return ResultadoOperacao::ContaNaoEncontrada(destino);
        };
        conta_destino.aplicar(Transacao::Deposito(valor))
    }

    pub fn listar(&self) {
        for conta in self.contas.values() {
            conta.mostrar_saldo()
        }
    }
}
