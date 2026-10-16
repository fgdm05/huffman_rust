use std::collections::{HashMap, BinaryHeap};
use std::fs::File;
use std::io::{Cursor, Read, Write};
use byteorder::{BigEndian, WriteBytesExt, ReadBytesExt};
use std::io;
use utf8_read::Reader;
use std::io::BufWriter;
use std::io::BufReader;
use std::fmt;
use std::cmp::Ordering;
use std::cmp::Reverse;
use std::env;
use std::path::PathBuf;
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

impl Huffman {
    fn freq(&self) -> u32 {
        match self {
            Huffman::Leaf { freq, .. } |
            Huffman::Node { freq, .. } => *freq,
        }
    }
}

impl PartialEq for Huffman {
    fn eq(&self, other: &Self) -> bool {
        self.freq() == other.freq()
    }
}

impl Eq for Huffman {}

impl PartialOrd for Huffman {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Huffman {
    fn cmp(&self, other: &Self) -> Ordering {
        self.freq().cmp(&other.freq())
    }
}

impl fmt::Display for Huffman {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Huffman::Leaf { c, freq } => write!(f, "{} {}", c, freq),
            Huffman::Node { freq, left, right } => {
                write!(f, "[{}({} {})]\n", freq, left, right)
            }
        }
    }
}

/* Versão alternativa */ 
fn leiturac(arq:String) -> io::Result <()> {
    let mut fs = File::open(arq)?;
    let mut v:Vec<u8> = Vec::new();
    fs.read_to_end (&mut v)?;
    let mut buffer = Cursor::new(v);

    let tam = buffer.read_u16::<BigEndian>().unwrap();
    let mut c:char;
    let mut f:u32;
    println!("Número de símbolos: {tam}");
    for _i in 0..tam {
        c = char::from_u32(buffer.read_u32::<BigEndian>().unwrap()).unwrap();
        f = buffer.read_u32::<BigEndian>().unwrap();
        println!("{c} - {f}");
    }
    Ok(())
}

fn frequencia(arq:String, map_freq:&mut HashMap<char, u32>) -> io::Result<usize>  {
    let fs = File::open(arq)?;
    let mut buf = Reader::new(&fs);
    let conteudo = buf.into_iter(); 

    let mut num:usize = 0;
    let mut c:char;
    for r in conteudo {
        c = r.expect("frequencia:Erro na leitura de arquivo de entrada");
        num += 1;
        match map_freq.get(&c) {
            None => {map_freq.insert(c, 1);}
            Some (v) => {map_freq.insert(c, v+1);}
        }
    }
    Ok(num)

}

fn leitura(arq: String) -> io::Result<()> {
    let fs = File::open(arq)?;
    let mut buffer = BufReader::new(fs);

    let tam = buffer.read_u16::<BigEndian>()?;
    println!("Número de símbolos: {tam}");

    for _ in 0..tam {
        let c = char::from_u32(buffer.read_u32::<BigEndian>()?)
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidData,
                "Código Unicode inválido"
            ))?;

        let f = buffer.read_u32::<BigEndian>()?;
        println!("{c} - {f}");
    }

    Ok(())
}

fn prefixos(no: &Huffman, prefixo: String,  codigos : &mut HashMap<char, String>) {
    match no {
        Huffman::Leaf { c, freq } => {
            codigos.insert(*c, prefixo);
            return;
        },
        Huffman::Node { freq, left, right } => {
            prefixos(left, format!("{prefixo}0"), codigos);
            prefixos(right, format!("{prefixo}1"), codigos);
        }
    }
}


/// escrita da tabela de frequências no início do binário
/// tamanho da tabela                        <responsabilidade de escrita_freq>
/// sequência de pares                       (caracter, frequencia)
/// informacoes do arquivo
fn compactar(entrada: &str, saida: &str, map_freq: &HashMap<char, u32>, codigos: &HashMap<char, String>) -> io::Result<()> {
    
    let mut stdout = BufWriter::new(File::create(saida)?);
    let tam = u16::try_from(map_freq.len())
        .map_err(|_| io::Error::new(
            io::ErrorKind::InvalidData,
            "Quantidade de símbolos excede u16",
        ))?;
    
    // escrita tabela de frequencia
    stdout.write_u16::<BigEndian>(tam)?;
    for(&c, &freq) in map_freq {
        stdout.write_u32::<BigEndian>(c as u32)?;
        stdout.write_u32::<BigEndian>(freq)?;
    }

    let mut byte: u8 = 0;
    let mut bits_usados: u8 = 0;
    let texto = std::fs::read_to_string(entrada)?;
    for c in texto.chars() {
        let codigo = codigos.get(&c).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Não existe código Huffman para {c:?}"),
            )
        })?;
        for bit in codigo.bytes() {
            byte = (byte << 1) | u8::from(bit == b'1');
            bits_usados += 1;

            if bits_usados == 8 {
                stdout.write_all(&[byte])?;
                byte = 0;
                bits_usados = 0;
            }
        }
    }
    // Completa o último byte com zeros, se necessário.
    if bits_usados > 0 {
        byte <<= 8 - bits_usados;
        stdout.write_all(&[byte])?;
    }

    stdout.flush()?;

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        let arq = &args[1];
        let mut map_freq = HashMap::new();
        match frequencia(arq.to_string(), &mut map_freq) {
            Ok(t) => { println!("O arquivo possui {t} caracteres.");}
            Err(_) => {println!("Arquivo {arq} não existe.");}
        }

        for (key, value) in &map_freq {
            println!("{}: {}", key, value);
        }

        let mut heap: BinaryHeap<Reverse<Box<Huffman>>> = BinaryHeap::new();
        for (&key, &value) in &map_freq {
            heap.push( 
                Reverse(Box::new(Huffman::Leaf {
                    freq: value, c: key
                }))
            )
        }
        
        while heap.len() > 1{   
            let Reverse(esq) = heap.pop().unwrap();
            let Reverse(dir) = heap.pop().unwrap();

            let node_freq = esq.freq() + dir.freq();
            let mut node = Huffman::Node { 
                freq: node_freq, 
                left: esq, right: dir};
            heap.push(Reverse(Box::new(node)));
        }

        for Reverse(e) in heap.iter() {
            println!("{} ", e);
        }

        let Reverse(arvore) = heap.pop().unwrap();
        
        let mut codigos :HashMap::<char, String> = HashMap::new();
        prefixos(&arvore, String::new(), &mut codigos);
        
        let mut caminho = PathBuf::from(arq);
        caminho.set_extension("bin");
        if let Some(saida) = caminho.to_str(){
            match compactar(arq, saida, &map_freq, &codigos) {
                Ok(()) => println!("Arquivo compactado em {saida}"),
                Err(e) => eprintln!("Erro ao compactar: {e}"),
            }
        };
    } else {
        eprintln!("huffman arquivo.txt");
        eprintln!("saida esperada: arquivo.bin");
    }


}