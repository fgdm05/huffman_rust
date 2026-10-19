use std::collections::{BinaryHeap};
use std::fs::File;
use std::io::{Read, Write};
use byteorder::{BigEndian, ReadBytesExt};
use std::io;
use std::io::BufWriter;
use std::io::BufReader;
use std::fmt;
use std::cmp::Ordering;
use std::cmp::Reverse;
use std::env;
use std::path::PathBuf;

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

fn descompactar(entrada: &str, saida: &str) -> io::Result<()> {

    let mut stdin = BufReader::new(File::open(entrada)?);

    let mut heap: BinaryHeap<Reverse<Box<Huffman>>> = BinaryHeap::new();
    let qtd_chars = stdin.read_u16::<BigEndian>()?;
    for _ in 0..qtd_chars {
        let c = match char::from_u32(stdin.read_u32::<BigEndian>()?) {
            None => panic!("Um não-caractere foi lido da tabela de símbolos."),
            Some(x) => x
        };

        let freq = stdin.read_u32::<BigEndian>()?;
        heap.push(Reverse(Box::new(Huffman::Leaf {
                freq: freq, c: c
            }))
        );
    }

    while heap.len() > 1 {
        let Reverse(esq) = heap.pop().unwrap();
        let Reverse(dir) = heap.pop().unwrap();

        let freq = esq.freq() + dir.freq();

        heap.push(Reverse(Box::new(
            Huffman::Node {freq: freq, left: esq, right: dir}
        )));
    }

    let Reverse(huffman) = heap.pop().unwrap();
    let total_chars = huffman.freq();

    let mut stdout = BufWriter::new(File::create(saida)?);

    match *huffman {
        Huffman::Leaf { c, freq: _ } => {
            for _ in 0..huffman.freq() {
                write!(stdout, "{c}")?;
            }
            return Result::Ok(());
        },
        _ => {}
    };

    let bytes = &mut vec![];
    stdin.read_to_end( bytes)?;
    let mut huff_ref = huffman.as_ref();
    let mut chars_lidos = 0;
    for byte in bytes {

        let mut mask = 128;

        while mask > 0 {
            match huff_ref {
                Huffman::Leaf { c, freq: _ } => {
                    chars_lidos += 1;
                    write!(stdout, "{c}")?;
                    huff_ref = huffman.as_ref();
                },
                Huffman::Node { freq: _, left, right} => {
                    huff_ref = if (*byte & mask) == 0 {
                        left.as_ref()
                    } else {
                        right.as_ref()
                    };
                    mask >>= 1;
                }
            };

            if chars_lidos == total_chars { break; }
        }
        if chars_lidos == total_chars { break; }
    }

    // verificacao se o fim do último caractere coincide com o fim do último byte
    if chars_lidos != total_chars {
        match huff_ref {
            Huffman::Leaf { c, freq: _ } => {
                write!(stdout, "{c}")?;
            },
            _ => {}
        };
    }

    stdout.flush()?;

    Result::Ok(())
}

fn main() {

    let args: Vec<String> = env::args().collect();
    
    if args.len() == 3 {

        descompactar(&args[1], &args[2]);
        println!("Arquivo gerado com sucesso!");

    } else {
        eprintln!("Informe um arquivo para descompactar e o nome desejado:");
        eprintln!("descompactador <arquivo_compactado> <nome_desejado_com_extensao>");
    }
}
