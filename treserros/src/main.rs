fn main() {
    let nome = String::from("Ana");
    let outro = &nome;
    println!("{nome}");

    let mut saldo = 1000;
    adicionar(&mut saldo, 500);
    println!("{saldo}");

    let titular = Some(String::from("Bruno"));
    match &titular {
        Some(t) => println!("Titular: {t}"),
        None => println!("Sem titular"),
    }
    println!("{titular:?}");
}

fn adicionar(valor: &mut i64, extra: i64) {
    *valor += extra;
}
