// ex01_verificar_primeiro

pub fn verificar_primeiro(list: &[i32]) -> Option<i32> {
    if list.is_empty() {
        None
    } else {
        Some(list[0]) 
    }
}

// Adicione isso para conseguir rodar o arquivo:
fn main() {
    let lista = [10, 20, 30];
    match verificar_primeiro(&lista) {
        Some(valor) => println!("O primeiro valor é: {}", valor),
        None => println!("A lista está vazia!"),
    }
} 


// Complexidade : 0(1) - Complexidade constante, pois acessamos apenas o primeiro elemento da lista, independentemente do tamanho da lista.