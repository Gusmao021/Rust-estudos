mod conta;
mod resultado;
mod transacao;

use crate::transacao::Transacao;
use conta::Conta;
fn main() {
    let mut cliente1 = Conta::new("Antonio miguel Alves Marques", 1);

    let mut cliente2 = Conta::new("Daniel Gusmao", 2);

    println!(
        "Depósito de R$ 100,00: {:?}",
        cliente1.depositar(10000).mensagem()
    );
    println!("Saque de R$ 30,00: {}", cliente1.sacar(3000).mensagem());
    println!("Saque de R$ 500,00: {}", cliente1.sacar(50000).mensagem());
    cliente1.mostrar_saldo();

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

    for transacao in transacoes {
        println!(
            "{} -> {:?}",
            transacao.descrever(),
            cliente2.aplicar(transacao).mensagem()
        );
    }
    cliente2.extrato();

    println!("Iniciais: {}", cliente1.assinatura());
    println!("Iniciais: {}", cliente2.assinatura());

    println!("len: {}", "João".len());
    println!("chars: {}", "João".chars().count());
}
