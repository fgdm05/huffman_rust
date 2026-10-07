// > compactador texto.txt
// texto.bin
//
// > descompactador teste.bin
// texto.txt
//
// 0xFF00
// BigEndian    1111 1111 0000 0000
// LittleEndian 0000 0000 1111 1111


// ler o arquivo caracter por caracter
// compor o hashmap somando +1
// fazer a árvore de huffman
// definir os códigos pelo caminho da árvore
// escrever texto codificado no formato
    // tabela de freq
    // texto codificado

// ler o arquivo .bin (ver formato do cabeçalho no RustExeHuffman.pdf)


enum Huffman {
    Leaf {c:char, freq:u32},
    Node {freq:u32,
          left :Box<Huffman>,
          right:Box<Huffman>}
}

fn main() {
    println!("Inicializando árvore huffman");
}
