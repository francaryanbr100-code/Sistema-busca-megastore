use std::collections::HashMap;

// Estrutura de um produto
#[derive(Debug, Clone)]
struct Produto {
    id: usize,
    nome: String,
    categoria: String,
}

// Sistema de busca
struct SistemaBusca {
    indice: HashMap<String, Vec<usize>>, // palavra -> lista de IDs
    produtos: HashMap<usize, Produto>,   // ID -> Produto
}

impl SistemaBusca {
    fn new() -> Self {
        SistemaBusca {
            indice: HashMap::new(),
            produtos: HashMap::new(),
        }
    }

    // Adicionar produto ao sistema
    fn adicionar_produto(&mut self, produto: Produto) {
        let id = produto.id;

        // Indexa palavras do nome e categoria
        let texto = format!("{} {}", produto.nome, produto.categoria);

        for palavra in texto.split_whitespace() {
            let chave = palavra.to_lowercase();
            self.indice
                .entry(chave)
                .or_insert(Vec::new())
                .push(id);
        }

        self.produtos.insert(id, produto);
    }

    // Buscar produtos
    fn buscar(&self, consulta: &str) -> Vec<&Produto> {
        let mut contagem: HashMap<usize, usize> = HashMap::new();

        for palavra in consulta.split_whitespace() {
            let chave = palavra.to_lowercase();

            if let Some(ids) = self.indice.get(&chave) {
                for id in ids {
                    *contagem.entry(*id).or_insert(0) += 1;
                }
            }
        }

        // Ordena por relevância (quantidade de matches)
        let mut resultados: Vec<(usize, usize)> = contagem.into_iter().collect();
        resultados.sort_by(|a, b| b.1.cmp(&a.1));

        // Retorna produtos ordenados
        resultados
            .iter()
            .filter_map(|(id, _)| self.produtos.get(id))
            .collect()
    }
}

fn main() {
    let mut sistema = SistemaBusca::new();

    // Adicionando produtos
    sistema.adicionar_produto(Produto {
        id: 1,
        nome: "Notebook Gamer".to_string(),
        categoria: "Eletronicos".to_string(),
    });

    sistema.adicionar_produto(Produto {
        id: 2,
        nome: "Mouse Gamer".to_string(),
        categoria: "Acessorios".to_string(),
    });

    sistema.adicionar_produto(Produto {
        id: 3,
        nome: "Camisa Preta".to_string(),
        categoria: "Vestuário".to_string(),
    });

    // Busca
    let resultados = sistema.buscar("gamer");

    println!("Resultados da busca:");
    for produto in resultados {
        println!("{} - {}", produto.id, produto.nome);
    }
}
