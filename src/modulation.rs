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

pub fn qpsk_demodulate(symbols: &[IQ]) -> Vec<u8> {
    // Sign-based detection
    let mut demod: Vec<u8> = Vec::with_capacity(symbols.len() * 2);
    for iq in symbols {
      demod.push(if iq.q < 0.0 { 1 } else { 0 });
      demod.push(if iq.i < 0.0 { 1 } else { 0 });
    }
    demod
}

pub fn qpsk_demodulate_min_distance(symbols: &[IQ]) -> Vec<u8> {
    // Minimum Euclidean distance detection
    const A: f64 = std::f64::consts::FRAC_1_SQRT_2;

    let constellation = [
        (IQ { i:  A, q:  A }, [0, 0]),
        (IQ { i: -A, q:  A }, [0, 1]),
        (IQ { i: -A, q: -A }, [1, 1]),
        (IQ { i:  A, q: -A }, [1, 0]),
    ];
    
    let mut demod: Vec<u8> = Vec::with_capacity(symbols.len() * 2);
    
    for iq in symbols {
        let mut min_distance = f64::INFINITY;
        let mut best_bits = [0, 0];

        for (ideal, bits) in &constellation {
            let distance = (iq.i - ideal.i).powi(2)
                         + (iq.q - ideal.q).powi(2);

            if distance < min_distance {
                min_distance = distance;
                best_bits = *bits;
            }
        }
        demod.extend(best_bits);
    }
    demod
}