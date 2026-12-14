#[derive(Debug)]
struct Conta {
    titular: String,
    numero: u32,
    saldo: i64, // em centavos
}
enum Transacao {
    Deposito(i64),
    Saque(i64),
    Transferencia { valor: i64, destino: u32 },
}
enum ResultadoOperacao {
    Ok,
    ValorInvalido,
    SaldoInsuficiente { faltam: i64 },
    ContaNaoEncontrada(u32),
}

impl ResultadoOperacao {
    fn mensagem(&self) -> String {
        match self {
            ResultadoOperacao::Ok => String::from("OK"),
            ResultadoOperacao::ValorInvalido => format!("Valor Invalido"),
            ResultadoOperacao::SaldoInsuficiente { faltam } => format!(
                "Saldo da conta insuficiente, faltam R$ {},{:02}",
                faltam / 100,
                faltam % 100
            ),
            ResultadoOperacao::ContaNaoEncontrada(numero) => {
                format!("Conta: {numero} não encontrada")
            }
        }
    }
}

impl Transacao {
    fn descrever(&self) -> String {
        match self {
            Transacao::Deposito(valor) => format!("Depósito de {valor}"),
            Transacao::Saque(valor) => format!("Saque de {valor}"),
            Transacao::Transferencia { valor, destino } => {
                format!("Transferência de {valor} para {destino}")
            }
        }
    }
}

impl Conta {
    fn new(titular: &str, numero: u32) -> Self {
        //Ele vai criar um objeto da classe Conta, então não precisa passar nenhum self pra ele, apenas os atributos requeridos pelo struct
        Self {
            titular: titular.to_string(),
            numero,
            saldo: 0,
        }
    }

    fn depositar(&mut self, valor: i64) -> ResultadoOperacao {
        //Aqui o self precisa ser passado como referencia para não tirar o ownership do cliente e tem que ser passavel como mutavol pois estamos altterando uma variavel do objeto passado
        if valor > 0 {
            self.saldo += valor;
            ResultadoOperacao::Ok
        } else {
            ResultadoOperacao::ValorInvalido
        }
    }

    fn sacar(&mut self, valor: i64) -> ResultadoOperacao {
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

    fn mostrar_saldo(&self) {
        //Mesma razão de cima
        let sinal = if self.saldo < 0 { "-" } else { "" };
        let saldo_inteiro = self.saldo / 100;
        let saldo_centavos = self.saldo % 100;
        println!(
            "Conta {} ({}): R$ {}{},{:02}",
            self.numero,
            self.titular,
            sinal,
            saldo_inteiro.abs(),
            saldo_centavos.abs()
        )
    }

    fn aplicar(&mut self, t: &Transacao) -> ResultadoOperacao {
        match t {
            Transacao::Deposito(valor) => self.depositar(*valor),
            Transacao::Saque(valor) => self.sacar(*valor),
            Transacao::Transferencia { valor, destino: _ } => self.sacar(*valor),
        }
    }
}

fn main() {
    let mut cliente1: Conta = Conta::new("Ana", 1);
    let mut cliente2: Conta = Conta::new("Kevin", 2);

    let mut contas = [
        Conta::new("Ana", 1),
        Conta::new("Kevin", 2),
        Conta::new("Bia", 3),
    ];

    println!(
        "Depósito de 1000,00 na conta 1: {}",
        cliente1.depositar(100000).mensagem()
    );

    println!(
        "Depósito de -1,00 na conta 1: {}",
        cliente2.depositar(-100).mensagem()
    );

    println!(
        "Saque de 100,00 na conta 1: {}",
        cliente1.sacar(10000).mensagem()
    );

    println!(
        "Saque de -0,10 na conta 2: {}",
        cliente2.sacar(-10).mensagem()
    );

    cliente1.mostrar_saldo();
    cliente2.mostrar_saldo();

    println!("O saldo da conta 1 é de {} Centavos", cliente1.saldo()); //Não ficou claro se tinha que ter algum tipo de tratamento entãp vpu deixar como está

    println!("{cliente1:?}");
    println!("{cliente1:#?}");

    let transacoes = [
        Transacao::Deposito(5000),
        Transacao::Saque(1000),
        Transacao::Transferencia {
            valor: (200),
            destino: (5),
        },
        Transacao::Saque(-100),
        Transacao::Deposito(-200),
        Transacao::Saque(999999999),
    ];
    for t in &transacoes {
        println!("{} -> {}", t.descrever(), cliente1.aplicar(t).mensagem());
        cliente1.mostrar_saldo();
    }

    let numero = 2;
    match buscar_contas(&contas, numero) {
        Some(c) => c.mostrar_saldo(),
        None => println!("Conta {numero} não encontrada"),
    }

    let numero = 99;
    match buscar_contas(&contas, numero) {
        Some(c) => c.mostrar_saldo(),
        None => println!("Conta {numero} não encontrada"),
    }

    let numero = 3;
    if let Some(c) = buscar_contas(&contas, numero) {
        c.mostrar_saldo();
    } else {
        println!("Conta {numero} não encontrada")
    }

    println!(
        "Depósito de 50,00 na conta 2: {}",
        depositar_na_conta(&mut contas, 2, 5000).mensagem()
    );

    println!(
        "Depósito de 100,00 na conta 99: {}",
        depositar_na_conta(&mut contas, 99, 10000).mensagem()
    );

    println!(
        "Depósito de -50,00 na conta 2: {}",
        depositar_na_conta(&mut contas, 2, -5000).mensagem()
    );

    if let Some(c) = buscar_contas(&contas, 2) {
        c.mostrar_saldo();
    }
}

fn buscar_contas(contas: &[Conta], numero: u32) -> Option<&Conta> {
    for conta in contas {
        if conta.numero == numero {
            return Some(conta);
        }
    }
    None
}

fn buscar_contas_mut(contas: &mut [Conta], numero: u32) -> Option<&mut Conta> {
    for conta in contas {
        if conta.numero == numero {
            return Some(conta);
        }
    }
    None
}

fn depositar_na_conta(contas: &mut [Conta], numero: u32, valor: i64) -> ResultadoOperacao {
    let Some(c) = buscar_contas_mut(contas, numero) else {
        return ResultadoOperacao::ContaNaoEncontrada(numero);
    };

    c.depositar(valor)
}
