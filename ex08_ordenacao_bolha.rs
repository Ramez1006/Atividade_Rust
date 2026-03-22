//ex08_ordenacao_bolha: 


pub fn ordenacao_bolha(lista: &mut [i32]) {
    let n = lista.len();
    for i in 0..n {
        for j in 0..(n - i - 1) {
            if lista[j] > lista[j + 1] {
                // Em Rust, trocamos elementos usando o método swap
                lista.swap(j, j + 1);
            }
        }
    }
}

fn main() {
    // A lista precisa ser 'mut' porque o Bubble Sort altera os valores nela
    let mut numeros = [64, 34, 25, 12, 22, 11, 90];
    
    println!("Antes da ordenação: {:?}", numeros);
    ordenacao_bolha(&mut numeros);
    println!("Depois da ordenação: {:?}", numeros);
}
 
 // Complexidade : O(n^2) - Complexidade quadrática, pois o algoritmo de ordenação bolha utiliza dois loops aninhados para comparar e trocar elementos na lista. O número de comparações e trocas cresce quadráticamente com o tamanho da lista, tornando o algoritmo ineficiente para listas grandes.