// ex06_potencias_de_dois

pub fn potencias_de_dois(n: u64) {
    let mut i: u64 = 1;

    while i < n {
        println!("{}", i);
        i *= 2;
    }
}

// Adicione a função main para executar o código:
fn main() {
    let limite = 100;
    println!("Potências de 2 menores que {}:", limite);
    potencias_de_dois(limite);
}

// Complexidade : O(log n) - Complexidade logarítmica, pois a função imprime as potências de 2 até o valor n. A cada iteração, o valor de i é multiplicado por 2, o que significa que o número de iterações necessárias para alcançar ou ultrapassar n cresce logaritmicamente com o valor de n.