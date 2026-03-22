   //ex04_pares_com_soma:

   pub fn pares_com_soma(lista: &[i32], alvo: i32) {
    let n = lista.len();
    for i in 0..n {
        for j in (i + 1)..n {
            if lista[i] + lista[j] == alvo {
                println!("{} + {} = {}", lista[i], lista[j], alvo);
            }
        }
    }
} // <--- Faltava fechar esta chave antes do comentário!

fn main() {
    let lista = [1, 2, 3, 4, 5, 6];
    let alvo = 7;
    println!("Pares que somam {}:", alvo);
    pares_com_soma(&lista, alvo);
}

// Complexidade : O(n^2) - Complexidade quadrática...

    // Complexidade : O(n^2) - Complexidade quadrática, pois o algoritmo utiliza dois loops aninhados para verificar todas as combinações possíveis de pares na lista. O número de comparações cresce quadráticamente com o tamanho da lista.