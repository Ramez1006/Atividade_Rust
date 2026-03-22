# Exercicio 1: 

pub fn verificar_primeiro(list: &[i32]) -> Option<i32> {
    if list.is_empty() {
        None
    } else {
        Some(list[0])
    }

// Complexidade : 0(1) - Complexidade constante, pois acessamos apenas o primeiro elemento da lista, independentemente do tamanho da lista.

# Exercicio 2: 


 pub fn somar_lista(list: &[i32]) -> i32 {
//let mut total = 0; 
//for &elemento in list {    
   // total += elemento;
//}
//total   
//}

// Obs: não entendi o porque é let mut total = 0;  e porque é necessário o mut, se a variável total não é alterada dentro do loop for, e sim apenas acumulada.
// Dessa maneira não consegui fazer, e porque também é " &elemento" ? 

// Complexidade : O(n) - Complexidade linear, pois precisamos iterar por todos os elementos da lista para calcular a soma total. 
//O tempo de execução aumenta linearmente com o tamanho da lista.
// complexidade consegui fazer porque tinha feito anteriormente no phyton.

# Exercicio 3:
 

 pub fn busca_binaria(lista: &[i32], alvo: i32) -> Option<usize> {
    let mut esquerda: isize = 0;
    let mut direita: isize = lista.len() as isize - 1;

    while esquerda <= direita {
        let meio = esquerda + (direita - esquerda) / 2;
        let valor_meio = lista[meio as usize];

        if valor_meio == alvo {
            return Some(meio as usize);
        } else if valor_meio < alvo {
            esquerda = meio + 1;
        } else {
            direita = meio - 1;
        }
    }

    // Obs vi no exercicio que pediu para usar o lista[idx] e não entendi o porque,
    // se a função busca_binaria é para encontrar o índice do elemento alvo na lista, e não o valor do elemento em si, por isso deixei dessa maneira.
   // Complexidade : O(log n) - Complexidade logarítmica, pois a busca binária divide a lista em metades a cada iteração, reduzindo significativamente o número de comparações necessárias para encontrar o elemento alvo.

   # Exercicio 4:

   pub fn pares_com_soma(lista: &[i32], alvo: i32) {
    let n = lista.len();
    for i in 0..n {
        for j in (i + 1)..n {
            if lista[i] + lista[j] == alvo {
                println!("{} + {} = {}", lista[i], lista[j], alvo);
            }
        }
    }

    // Complexidade : O(n^2) - Complexidade quadrática, pois o algoritmo utiliza dois loops aninhados para verificar todas as combinações possíveis de pares na lista. O número de comparações cresce quadráticamente com o tamanho da lista.

# Exercicio 5:

    pub fn imprimir_pares_e_pares(lista: &[i32]) {
        // Bloco 1 - Imprime cada elemento individualmente
        for &x in lista {
            println!("{}", x);
        }

        // Bloco 2 - Imprime todos os pares possíveis (inclusive o número com ele mesmo)
    for &x in lista {
        for &y in lista {
            println!("({}, {})", x, y);
        }
    }
}

// Complexidade : O(n^2) - Complexidade quadrática, pois o segundo bloco de código utiliza dois loops aninhados para imprimir todos os pares possíveis de elementos na lista. O número de pares cresce quadráticamente com o tamanho da lista. O primeiro bloco tem complexidade O(n), mas o segundo bloco domina a complexidade total do algoritmo.

# Exercicio 6:

pub fn potencias_de_dois(n: u64) {
    let mut i: u64 = 1;
    
    while i < n {
        println!("{}", i);
        i *= 2;
    }
}

// Complexidade : O(log n) - Complexidade logarítmica, pois a função imprime as potências de 2 até o valor n. A cada iteração, o valor de i é multiplicado por 2, o que significa que o número de iterações necessárias para alcançar ou ultrapassar n cresce logaritmicamente com o valor de n.


# Exercicio 7:

pub fn fibonacci_recursivo(n: u64) -> u64 {
    if n <= 1 {
        return n; // Caso base: a âncora que impede a recursão infinita
    }
    
    fibonacci_recursivo(n - 1) + fibonacci_recursivo(n - 2)
}

// Complexidade : O(2^n) - Complexidade exponencial, pois a função Fibonacci recursiva faz chamadas recursivas para calcular os valores de Fibonacci. Cada chamada gera duas novas chamadas, resultando em um crescimento exponencial do número de chamadas à medida que n aumenta. Isso torna a função ineficiente para valores maiores de n.


# Exercicio 8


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
 
 // Complexidade : O(n^2) - Complexidade quadrática, pois o algoritmo de ordenação bolha utiliza dois loops aninhados para comparar e trocar elementos na lista. O número de comparações e trocas cresce quadráticamente com o tamanho da lista, tornando o algoritmo ineficiente para listas grandes.

 # Exercicio 9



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

    c // Retorna a matriz resultante
}

// Complexidade : O(n^3) - Complexidade cúbica, pois o algoritmo de produto de matrizes utiliza três loops aninhados para calcular o produto escalar de cada linha da matriz A com cada coluna da matriz B. O número de operações cresce cúbicamente com o tamanho das matrizes, tornando o algoritmo ineficiente para matrizes grandes.


# Exercicio 10 


pub fn merge_sort(mut lista: Vec<i32>) -> Vec<i32> {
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

// Complexidade : O(n log n) - Complexidade logarítmica, pois o algoritmo de ordenação merge sort divide a lista em metades recursivamente (log n) e depois mescla as partes ordenadas (n). O número total de operações cresce como n log n, tornando o merge sort eficiente para listas grandes.


