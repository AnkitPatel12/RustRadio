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