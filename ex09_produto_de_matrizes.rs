pub fn produto_de_matrizes(a: &Vec<Vec<i64>>, b: &Vec<Vec<i64>>) -> Vec<Vec<i64>> {
    let n = a.len();
    // Cria a matriz C preenchida com zeros, com n linhas e n colunas
    let mut c = vec![vec![0i64; n]; n];

    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                // Cálculo do produto escalar da linha de A pela coluna de B
                c[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    c
}

fn main() {
    // Definindo duas matrizes 2x2 para teste
    let m1 = vec![
        vec![1, 2],
        vec![3, 4]
    ];
    let m2 = vec![
        vec![5, 6],
        vec![7, 8]
    ];

    println!("Calculando o produto das matrizes...");
    let resultado = produto_de_matrizes(&m1, &m2);

    // Imprime o resultado formatado
    for linha in resultado {
        println!("{:?}", linha);
    }
}


// Complexidade : O(n^3) - Complexidade cúbica, pois o algoritmo de produto de matrizes utiliza três loops aninhados para calcular o produto escalar de cada linha da matriz A com cada coluna da matriz B. O número de operações cresce cúbicamente com o tamanho das matrizes, tornando o algoritmo ineficiente para matrizes grandes.