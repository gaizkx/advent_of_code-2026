use crate::utils::exercise_result::ExResult;

const ZERO_BYTE: u8 = b'?';

pub fn solve(input: &str) -> ExResult<usize> {
    let part1 = input.lines()
        .map(calc_min_instructions)
        .sum();

    let mut long_barcode = input.to_owned();
    // Quitar saltos de línea
    long_barcode.retain(|c| !c.is_whitespace());

    let part2 = calc_min_instructions(&long_barcode);

    ExResult { part1, part2 }
}

pub fn calc_min_instructions(barcode: &str) -> usize {
    let bytes: Vec<u8> = barcode.bytes().collect();

    let length = bytes.len();

    for size in 1..=length {
        if test_length(&bytes, size) {
            return size;
        }
    }

    panic!("No se ha podido detectar un mínimo en {barcode}");
}

fn test_length(barcode: &[u8], size: usize) -> bool {
    let mut sample = vec![ZERO_BYTE; size];

    for chunk in barcode.chunks(size) {
        for (s, &c) in sample.iter_mut().zip(chunk) {
            if *s == ZERO_BYTE {
                *s = c;
            } else if *s != c && c != ZERO_BYTE {
                return false;
            }
        }
    }

    true
}

// o    // inicial
// ?
// ?
// v    // Cambia
// ?
// ?
// ?
// y    // No descambia

// o?
// ?v   -> el sample inicial sería ov
// ??
// ?y   // No descambia

// o?? // Sample inicial de 3 bytes que sería oy?
// v?? // Cambia
// ?y? // No descambia

// o??v // Sample inicial
// ???y // Cambia y no descambia

// o??v? // Sample inicial sería 0?yv?
// ??y?? // Cambia, pero el sample inicial se mantiene
