mod banco;
mod conta;
mod resultado;
mod transacao;

use banco::Banco;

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
    println!(
        "Ana deposita R$ 500,00: {}",
        banco.depositar(ana, 50000).mensagem()
    );
    println!(
        "Kevin deposita R$ 100,00: {}",
        banco.depositar(kevin, 10000).mensagem()
    );
    println!(
        "Bia deposita R$ -10,00: {}",
        banco.depositar(bia, -1000).mensagem()
    );
    println!(
        "Depósito na conta 99: {}",
        banco.depositar(99, 1000).mensagem()
    );

    // ===== Transferências =====
    println!("\n=== Transferências ===");
    println!(
        "Ana → Kevin, R$ 200,00: {}",
        banco.transferir(ana, kevin, 20000).mensagem()
    );
    println!(
        "Ana → conta 99, R$ 50,00: {}",
        banco.transferir(ana, 99, 5000).mensagem()
    );
    println!(
        "Bia → Ana, R$ 1000,00: {}",
        banco.transferir(bia, ana, 100000).mensagem()
    );
    println!(
        "Kevin → Kevin, R$ 10,00: {}",
        banco.transferir(kevin, kevin, 1000).mensagem()
    );

    // ===== Situação final =====
    println!("\n=== Saldos finais ===");
    banco.listar();
}
