use std::char::ToUppercase;
use std::result;

use crate::resultado::ResultadoOperacao;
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

    pub fn depositar(&mut self, valor: i64) -> ResultadoOperacao {
        //Aqui o self precisa ser passado como referencia para não tirar o ownership do cliente e tem que ser passavel como mutavol pois estamos altterando uma variavel do objeto passado
        if valor > 0 {
            self.saldo += valor;
            ResultadoOperacao::Ok
        } else {
            ResultadoOperacao::ValorInvalido
        }
    }

    pub fn sacar(&mut self, valor: i64) -> ResultadoOperacao {
        //Mesmo motivo do de cima
        if valor <= 0 {
            return ResultadoOperacao::ValorInvalido;
        }

        if self.saldo < valor {
            let falta: i64 = self.saldo - valor;
            return ResultadoOperacao::SaldoInsuficiente {
                faltam: (falta.abs()),
            };
        }
        self.saldo -= valor;
        ResultadoOperacao::Ok
    }

    fn saldo(&self) -> i64 {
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

    pub fn aplicar(&mut self, t: Transacao) -> ResultadoOperacao {
        let resultado = match t {
            Transacao::Deposito(valor) => self.depositar(valor),
            Transacao::Saque(valor) => self.sacar(valor),
            Transacao::Transferencia { valor, destino: _ } => self.sacar(valor),
        };

        if let ResultadoOperacao::Ok = resultado {
            self.historico.push(t);
        };

        resultado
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
