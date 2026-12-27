use crate::iq::IQ;

pub fn bit_error_rate(tx_bits: &[u8], rx_bits: &[u8]) -> f64 {
    assert!(!tx_bits.is_empty());
    assert_eq!(tx_bits.len(), rx_bits.len());
    
    let total_transmitted_bits = tx_bits.len();
    let errors = tx_bits.iter()
    .zip(rx_bits.iter())
    .filter(|(tx, rx)| tx != rx)
    .count();

    errors as f64 / total_transmitted_bits as f64

}

pub fn evm(tx_symbols: &[IQ], rx_symbols: &[IQ]) -> f64 {
    let mut error = 0.0;
    let mut reference = 0.0;
    for (tx, rx) in tx_symbols.iter().zip(rx_symbols.iter()) {
        error += ((tx.i - rx.i).powi(2) + (tx.q - rx.q).powi(2));
        reference += ((tx.i).powi(2) + (tx.q).powi(2));
    }

    assert!(reference > 0.0);
    (error/ reference).sqrt() 
}


