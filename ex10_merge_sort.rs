pub fn merge_sort(lista: Vec<i32>) -> Vec<i32> {
    let n = lista.len();
    if n <= 1 {
        return lista;
    }

    let meio = n / 2;
    // Divide a lista em duas partes (slices)
    let esquerda = merge_sort(lista[..meio].to_vec());
    let direita = merge_sort(lista[meio..].to_vec());

    mesclar(esquerda, direita)
}

fn mesclar(esquerda: Vec<i32>, direita: Vec<i32>) -> Vec<i32> {
    let mut resultado = Vec::new();
    let (mut i, mut j) = (0, 0);

    // Compara os elementos das duas listas e adiciona o menor ao resultado
    while i < esquerda.len() && j < direita.len() {
        if esquerda[i] < direita[j] {
            resultado.push(esquerda[i]);
            i += 1;
        } else {
            resultado.push(direita[j]);
            j += 1;
        }
    }

    // Adiciona o que sobrou de cada lista
    resultado.extend_from_slice(&esquerda[i..]);
    resultado.extend_from_slice(&direita[j..]);

    resultado
}

fn main() {
    let lista = vec![38, 27, 43, 3, 9, 82, 10];
    println!("Lista original: {:?}", lista);
    
    let lista_ordenada = merge_sort(lista);
    println!("Lista ordenada (Merge Sort): {:?}", lista_ordenada);
}

// Complexidade : O(n log n) - Complexidade logarítmica, pois o algoritmo de ordenação merge sort divide a lista em metades recursivamente (log n) e depois mescla as partes ordenadas (n). O número total de operações cresce como n log n, tornando o merge sort eficiente para listas grandes.

