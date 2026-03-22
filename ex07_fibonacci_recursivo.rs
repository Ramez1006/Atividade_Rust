//ex07_fibonacci_recursivo: 


pub fn fibonacci_recursivo(n: u64) -> u64 {
    if n <= 1 {
        return n; // Caso base
    }

    // Note que removi o ";" no final para o Rust entender que este é o retorno
    fibonacci_recursivo(n - 1) + fibonacci_recursivo(n - 2)
}

fn main() {
    let n = 10;
    let resultado = fibonacci_recursivo(n);
    println!("O {}º termo de Fibonacci é: {}", n, resultado);
}

// Complexidade : O(2^n) - Complexidade exponencial, pois a função Fibonacci recursiva faz chamadas recursivas para calcular os valores de Fibonacci. Cada chamada gera duas novas chamadas, resultando em um crescimento exponencial do número de chamadas à medida que n aumenta. Isso torna a função ineficiente para valores maiores de n.