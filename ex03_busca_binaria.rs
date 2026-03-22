pub fn busca_binaria(lista: &[i32], alvo: i32) -> Option<usize> {
    let mut esquerda: isize = 0;
    let mut direita: isize = lista.len() as isize - 1;

    while esquerda <= direita {
        let meio = (esquerda + direita) / 2;
        let idx = meio as usize; // Converte para acessar a lista

        if lista[idx] == alvo {
            return Some(idx); // Encontrou! Retorna o índice
        } else if lista[idx] < alvo {
            esquerda = meio + 1;
        } else {
            direita = meio - 1;
        }
    }

    None // Não encontrou nada
}

// Adicione a função main abaixo para executar o código:
fn main() {
    let lista_ordenada = [10, 20, 30, 40, 50, 60, 70];
    let alvo = 40;

    match busca_binaria(&lista_ordenada, alvo) {
        Some(indice) => println!("O número {} foi encontrado no índice: {}", alvo, indice),
        None => println!("O número {} não está na lista.", alvo),
    }
}