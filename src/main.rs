mod iq;
mod modulation;

use crate::modulation::{
    qpsk_modulate,
    qpsk_demodulate,
    qpsk_demodulate_min_distance,
};

fn message_to_bits(message: &str) -> Vec<u8> {
    let mut bit: Vec<u8> = Vec::with_capacity(message.len() * 8);
    for byte in message.as_bytes() {
        for i in (0..8).rev() {
            bit.push((byte >> i) & 1);
        }
    }
    bit
}

fn bits_to_message(bits: &[u8]) -> String {
    let mut bytes: Vec<u8> = Vec::with_capacity(bits.len() / 8);
    for chunk in bits.chunks(8) {
        let mut byte = 0;
        for i in chunk {
            byte = (byte << 1) | i;
        }
        bytes.push(byte);
    }
    String::from_utf8(bytes).unwrap()
}

fn main() {
    let message = "Hello RustRadio";

    // Transmitter
    let tx_bits = message_to_bits(message);
    let tx_symbols = qpsk_modulate(&tx_bits);

    // Receiver
    let rx_bits = qpsk_demodulate(&tx_symbols);
    let rx_bits_min = qpsk_demodulate_min_distance(&tx_symbols);

    let rx_message = bits_to_message(&rx_bits);

    // Verify correctness
    assert_eq!(tx_bits, rx_bits);
    assert_eq!(tx_bits, rx_bits_min);
    assert_eq!(message, rx_message);

    // Results
    println!("Transmitted: {}", message);
    println!("Received:    {}", rx_message);
    println!("Total bits:  {}", tx_bits.len());
    println!("IQ symbols:  {}", tx_symbols.len());
    println!("Loopback test PASSED");
}
