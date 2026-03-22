    //ex05_imprimir_pares_e_pares:

    pub fn imprimir_pares_e_pares(lista: &[i32]) {
        // Bloco 1 - Imprime cada elemento individualmente
        for &x in lista {
            println!("{}", x);
        }
    
        // Bloco 2 - Imprime todos os pares possíveis
        for &x in lista {
            for &y in lista {
                println!("({}, {})", x, y);
            }
        }
    }
    
    // Função necessária para o Code Runner executar o arquivo
    fn main() {
        let dados = [1, 2, 3];
        println!("Executando imprimir_pares_e_pares:");
        imprimir_pares_e_pares(&dados);
    }
    

// Complexidade : O(n^2) - Complexidade quadrática, pois o segundo bloco de código utiliza dois loops aninhados para imprimir todos os pares possíveis de elementos na lista. O número de pares cresce quadráticamente com o tamanho da lista. O primeiro bloco tem complexidade O(n), mas o segundo bloco domina a complexidade total do algoritmo.