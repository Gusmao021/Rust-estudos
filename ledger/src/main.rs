struct Cliente {
    nome: String,
    saldo: i64,
}

impl Cliente {
    fn sacar(&mut self, valor: i64) -> bool {
        if valor <= 0 {
            return false;
        }
        if valor > self.saldo {
            return false;
        }
        self.saldo -= valor;
        true
    }
    fn depositar(&mut self, valor: i64) -> bool {
        if valor > 0 {
            self.saldo += valor;
            true
        } else {
            false
        }
    }
    fn mostrar_saldo(&self) {
        let sinal = if self.saldo < 0 { "-" } else { "" };
        let absoluto = self.saldo.abs();

        println!(
            "O saldo da conta do {} é: R$ {sinal}{},{:02}",
            self.nome,
            absoluto / CENTAVOS_PARA_REAL,
            absoluto % CENTAVOS_PARA_REAL
        );
    }
    fn new(nome: String, saldo: i64) -> Self {
        Cliente { nome, saldo }
    }
}

const CENTAVOS_PARA_REAL: i64 = 100;
fn main() {
    let mut cliente1 = Cliente::new(String::from("Daniel"), 100000);

    let mut cliente2 = Cliente::new(String::from("Marcos"), 300000);

    if cliente1.depositar(250000) {
        println!("Operação bem sucedida")
    } else {
        println!("Operação falhou")
    };

    if cliente1.sacar(100000) {
        println!("Operação bem sucedida")
    } else {
        println!("Operação falhou")
    };

    cliente1.mostrar_saldo();

    if cliente2.depositar(-100000) {
        println!("Operação bem sucedida")
    } else {
        println!("Operação falhou")
    };

    if cliente2.sacar(-200000) {
        println!("Operação bem sucedida")
    } else {
        println!("Operação falhou")
    };

    cliente2.mostrar_saldo();
}
