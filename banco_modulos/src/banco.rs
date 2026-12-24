use crate::conta::Conta;
use crate::resultado::ErroOperacao;
use crate::transacao::Transacao;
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

    pub fn depositar(&mut self, numero: u32, valor: i64) -> Result<(), ErroOperacao> {
        let Some(conta) = self.contas.get_mut(&numero) else {
            return Err(ErroOperacao::ContaNaoEncontrada(numero));
        };
        conta.aplicar(Transacao::Deposito(valor))?;
        Ok(())
    }

    pub fn transferir(
        &mut self,
        origem: u32,
        destino: u32,
        valor: i64,
    ) -> Result<(), ErroOperacao> {
        if origem == destino {
            return Err(ErroOperacao::MesmaConta());
        }

        if !self.contas.contains_key(&origem) {
            return Err(ErroOperacao::ContaNaoEncontrada(origem));
        }

        if !self.contas.contains_key(&destino) {
            return Err(ErroOperacao::ContaNaoEncontrada(destino));
        }

        let Some(conta_origem) = self.contas.get_mut(&origem) else {
            return Err(ErroOperacao::ContaNaoEncontrada(origem));
        };
        conta_origem.aplicar(Transacao::Transferencia { valor, destino })?;

        let Some(conta_destino) = self.contas.get_mut(&destino) else {
            return Err(ErroOperacao::ContaNaoEncontrada(destino));
        };
        conta_destino.aplicar(Transacao::Deposito(valor))
    }

    pub fn listar(&self) {
        for conta in self.contas.values() {
            conta.mostrar_saldo()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transferencia_para_conta_inexistente_nao_muda_saldo() {
        let mut banco = Banco::new();
        let ana = banco.abrir_conta("Ana");
        banco.depositar(ana, 10000).unwrap();

        assert_eq!(
            banco.transferir(ana, 99, 1000),
            Err(ErroOperacao::ContaNaoEncontrada(99))
        );

        assert_eq!(banco.contas.get(&ana).unwrap().saldo(), 10000)
    }
}
