use crate::iq::IQ;

pub fn qpsk_modulate(bits: &[u8]) -> Vec<IQ> {
    let a = std::f64::consts::FRAC_1_SQRT_2;
    let mut symbols: Vec<IQ> = Vec::with_capacity(bits.len() / 2);

    for chunk in bits.chunks(2) {
        let b0 = chunk[0];
        let b1 = chunk[1];
        let symbol = match (b0, b1) {
            (0, 0) => IQ { i: a, q: a },
            (0, 1) => IQ { i: -a, q: a },
            (1, 1) => IQ { i: -a, q: -a },
            (1, 0) => IQ { i: a, q: -a },
            _ => panic!("Invalid bits"),
        };
        symbols.push(symbol);
    }
    symbols
}
