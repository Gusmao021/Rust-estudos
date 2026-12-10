fn main() {
    let gols_flamengo: Option<u32> = Some(2);
    let vazio: Option<u32> = None;
    let marcador: Option<String> = Some(String::from("Arrascaeta"));

    match gols_flamengo {
        Some(gols) => println!("O Flamengo fez {} Gol(s)", gols),
        None => println!("Sem informação de jogo"),
    };

    match &marcador {
        Some(marcador) => println!("Gol de {}!", marcador),
        None => println!("Ninguem marcou"),
    };

    match vazio {
        None => println!("O vazio está vazio"),
        _ => println!("O vazio não está vazio"),
    };

    println!("{marcador:?}");
    println!("{vazio:?}");
    println!("{gols_flamengo:?}");

    let resultado = primeiro_gol(2, "Arrascaeta");

    match resultado {
        Some(artilheiro) => println!("Primeiro Gol de {}", artilheiro),
        None => println!("Não teve gol..."),
    }

    let resultado2 = primeiro_gol(0, "Arrascaeta");

    match resultado2 {
        Some(artilheiro) => println!("Primeiro Gol de {}", artilheiro),
        None => println!("Não teve gol..."),
    }

    for numero in [1, 9, 7, 10] {
        match posicao_da_camisa(numero) {
            Some(posicao) => println!("Camisa {numero}: {posicao}"),
            None => println!("Camisa {numero}: Sem posição cadastrada"),
        }
    }
}

fn primeiro_gol(gols_flamengo: u32, artilheiro: &str) -> Option<String> {
    if gols_flamengo == 0 {
        None
    } else {
        Some(artilheiro.to_string())
    }
}

fn posicao_da_camisa(numero: u8) -> Option<String> {
    match numero {
        1 => Some(String::from("Goleiro")),
        9 => Some(String::from("Centroavante")),
        10 => Some(String::from("Meia")),
        _ => None,
    }
}
