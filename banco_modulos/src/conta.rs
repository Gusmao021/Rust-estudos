use crate::banco::Banco;
use std::char::ToUppercase;
use std::result;

use crate::resultado::ErroOperacao;
use crate::resultado::formatar_reais;
use crate::transacao::Transacao;
pub struct Conta {
    titular: String,
    numero: u32,
    saldo: i64,
    historico: Vec<Transacao>,
}

impl Conta {
    pub fn new(titular: &str, numero: u32) -> Self {
        //Ele vai criar um objeto da classe Conta, então não precisa passar nenhum self pra ele, apenas os atributos requeridos pelo struct
        Self {
            titular: Self::captalizar(titular),
            numero,
            saldo: 0,
            historico: Vec::new(),
        }
    }

    pub fn depositar(&mut self, valor: i64) -> Result<(), ErroOperacao> {
        //Aqui o self precisa ser passado como referencia para não tirar o ownership do cliente e tem que ser passavel como mutavol pois estamos altterando uma variavel do objeto passado
        if valor > 0 {
            self.saldo += valor;
            Ok(())
        } else {
            Err(ErroOperacao::ValorInvalido)
        }
    }

    pub fn sacar(&mut self, valor: i64) -> Result<(), ErroOperacao> {
        //Mesmo motivo do de cima
        if valor <= 0 {
            return Err(ErroOperacao::ValorInvalido);
        }

        if self.saldo < valor {
            let falta: i64 = valor - self.saldo;
            return Err(ErroOperacao::SaldoInsuficiente { faltam: falta });
        }
        self.saldo -= valor;
        Ok(())
    }

    pub fn saldo(&self) -> i64 {
        //Nesse caso precisamos acessar o atributo saldo do objeto, usamos & para não tomar o ownership e nesse caso como nenhuma alteração é realizada não precisa ser mut
        self.saldo
    }

    pub fn mostrar_saldo(&self) {
        //Mesma razão de cima
        println!(
            "Conta {} ({}): R$ {}",
            self.numero,
            self.titular,
            formatar_reais(self.saldo)
        )
    }

    pub fn aplicar(&mut self, t: Transacao) -> Result<(), ErroOperacao> {
        match t {
            Transacao::Deposito(valor) => self.depositar(valor),
            Transacao::Saque(valor) => self.sacar(valor),
            Transacao::Transferencia { valor, destino: _ } => self.sacar(valor),
        }?;

        self.historico.push(t);
        Ok(())
    }

    pub fn extrato(&self) {
        let mut saldo = 0;
        println!("Descricao | Valor | Saldo ");
        for t in &self.historico {
            let diff = t.efeito();
            saldo += diff;
            println!(
                "{} | {} | {}",
                t.descrever(),
                formatar_reais(diff),
                formatar_reais(saldo)
            );
        }
        println!("Saldo Final: {}", formatar_reais(saldo));
    }

    fn captalizar(nome: &str) -> String {
        let nome = nome.trim();

        let mut fila_de_letras = nome.chars(); //['l', 'u' ,'c', 'a', 's']

        let Some(primeira_letra) = fila_de_letras.next() else {
            return String::new();
        };

        let resto_de_letras = fila_de_letras.as_str().to_lowercase();

        let nome_formatado = format!("{}{}", primeira_letra.to_uppercase(), resto_de_letras);

        nome_formatado
    }

    pub fn assinatura(&self) -> String {
        let mut resultado = String::new();

        for palavra in self.titular.split(" ") {
            let mut letras = palavra.chars();
            if let Some(primeira) = letras.next() {
                resultado.push(primeira);
            }
        }

        resultado.to_uppercase()
    }
}

#[cfg(test)]
mod tests {
    use crate::transacao::Transacao::Deposito;

    use super::*;

    #[test]
    fn conta_nova_comeca_zerada() {
        let conta = Conta::new("Marcelinho Carioca", 1);
        assert_eq!(conta.saldo, 0);
        assert_eq!(conta.historico.len(), 0);
    }
    #[test]
    fn deposito_valido_aumenta_saldo() {
        let mut conta = Conta::new("Raphael Pimentel", 2);
        assert_eq!(conta.depositar(50000), Ok(()));
        assert_eq!(conta.saldo, 50000);
    }

    #[test]
    fn deposito_negativo_devolve_erro() {
        let mut conta = Conta::new("Filipe Vaz", 3);
        assert_eq!(conta.depositar(-500), Err(ErroOperacao::ValorInvalido));
        assert_eq!(conta.saldo, 0)
    }

    #[test]
    fn saque_maior_que_saldo() {
        let mut conta = Conta::new("Marcos Outback", 4);
        conta.depositar(10000).unwrap();
        assert_eq!(
            conta.sacar(15000),
            Err(ErroOperacao::SaldoInsuficiente { faltam: 5000 })
        )
    }

    #[test]
    fn historia_nao_registra_erro() {
        let mut conta = Conta::new("Vitor Baiano", 5);
        conta.aplicar(Deposito(5000)).unwrap();
        assert_eq!(conta.historico.len(), 1);
        assert_eq!(
            conta.aplicar(Transacao::Deposito(-7000)),
            Err(ErroOperacao::ValorInvalido)
        );
        assert_eq!(conta.historico.len(), 1);
    }
}
