//ex02_somar_lista


pub fn somar_lista(list: &[i32]) -> i32 {
    let mut total = 0;
    for &elemento in list {
        total += elemento;
    }
    total
}

// Adicione a função main para o Code Runner conseguir executar
fn main() {
    let números = [10, 20, 30, 40];
    let resultado = somar_lista(&números);
    println!("A soma da lista é: {}", resultado);
}
    
    // Obs: não entendi o porque é let mut total = 0;  e porque é necessário o mut, se a variável total não é alterada dentro do loop for, e sim apenas acumulada.
    // Dessa maneira não consegui fazer, e porque também é " &elemento" ? 
    
    // Complexidade : O(n) - Complexidade linear, pois precisamos iterar por todos os elementos da lista para calcular a soma total. 
    //O tempo de execução aumenta linearmente com o tamanho da lista.
    // complexidade consegui fazer porque tinha feito anteriormente no phyton.