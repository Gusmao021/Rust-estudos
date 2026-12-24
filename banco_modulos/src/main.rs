mod banco;
mod conta;
mod registro;
mod resultado;
mod transacao;
mod traits;

use banco::Banco;
use registro::Registro;
use traits::Resumo;
use crate::{resultado::ErroOperacao, traits::imprimir_resumo, transacao::Transacao};

fn main() {
    let mut banco = Banco::new();

    // ===== Abertura de contas =====
    println!("=== Abrindo contas ===");
    let ana = banco.abrir_conta("ana");
    let kevin = banco.abrir_conta("kevin");
    let bia = banco.abrir_conta("bia");
    println!("Contas abertas: {ana}, {kevin}, {bia}");

    // ===== Depósitos =====
    println!("\n=== Depósitos ===");
    match banco.depositar(ana, 50000) {
        Ok(()) => println!("Ana deposita R$ 500,00: OK"),
        Err(e) => println!("Ana deposita R$ 500,00: {}", e.mensagem()),
    }

    match banco.depositar(kevin, 10000) {
        Ok(()) => println!("Kevin deposita R$ 100,00: OK"),
        Err(e) => println!("Kevin deposita R$ 100,00: {}", e.mensagem()),
    }

    match banco.depositar(bia, -1000) {
        Ok(()) => println!("Bia deposita R$ -10,00: OK"),
        Err(e) => println!("Bia deposita R$ -10,00: {}", e.mensagem()),
    }
    match banco.depositar(99, 1000) {
        Ok(()) => println!("Depósito na conta 99: OK"),
        Err(e) => println!("Depósito na conta 99: {}", e.mensagem()),
    }

    // ===== Transferências =====
    println!("\n=== Transferências ===");
    match banco.transferir(ana, kevin, 20000) {
        Ok(()) => println!("Ana → Kevin, R$ 200,00: OK"),
        Err(e) => println!("Ana → Kevin, R$ 200,00: {}", e.mensagem()),
    }
    match banco.transferir(ana, 99, 5000) {
        Ok(()) => println!("Ana → conta 99, R$ 50,00: OK"),
        Err(e) => println!("Ana → conta 99, R$ 50,00: {}", e.mensagem()),
    }
    match banco.transferir(bia, ana, 100000) {
        Ok(()) => println!("Bia → Ana, R$ 1000,00: OK"),
        Err(e) => println!("Bia → Ana, R$ 1000,00: {}", e.mensagem()),
    }
    match banco.transferir(kevin, kevin, 1000) {
        Ok(()) => println!("Kevin → Kevin, R$ 10,00: OK"),
        Err(e) => println!("Kevin → Kevin, R$ 10,00: {}", e.mensagem()),
    }

    // ===== Situação final =====
    println!("\n=== Saldos finais ===");
    banco.listar();

    println!("\n=== Abrindo Envelopes ===");

    let envelope = Registro::new(1, Transacao::Deposito(500000));
    let envelope2 = Registro::new(2, "Não sei pra que isso vai ser util pro banco, mas ok");
    let envelope3 = Registro::new(1, ErroOperacao::ValorInvalido);

    println!("{}", envelope.id());
    println!("{}", envelope2.id());

    println!("{:?}", envelope.item());
    println!("{:?}", envelope2.item());

    println!("{}",envelope.item().resumo());
    println!("{}",envelope3.item().resumo());

    imprimir_resumo(envelope.item());
    imprimir_resumo(envelope2.item());
    imprimir_resumo(envelope3.item());
    imprimir_resumo(&50000_i64);
}
