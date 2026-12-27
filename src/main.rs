mod iq;
mod modulation;
mod channel;
mod measurements;

use crate::measurements::{
    bit_error_rate,
    evm,
};

use crate::modulation::{
    qpsk_modulate,
    qpsk_demodulate,
    qpsk_demodulate_min_distance,
};

use crate::channel::{
    add_awgn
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
    String::from_utf8_lossy(&bytes).into_owned()
}

fn main() {
    let message = "Hello RustRadio";

    // Transmitter
    let tx_bits = message_to_bits(message);
    let tx_symbols = qpsk_modulate(&tx_bits);

    // Channel
    let rx_symbols = add_awgn(&tx_symbols, 1.5);

    // Receiver
    let rx_bits = qpsk_demodulate(&rx_symbols);
    let rx_bits_min = qpsk_demodulate_min_distance(&rx_symbols);

    assert_eq!(rx_bits, rx_bits_min);

    let rx_message = bits_to_message(&rx_bits);

    println!("Transmitted: {}", message);
    println!("Received:    {}", rx_message);
    println!("Bits match:  {}", tx_bits == rx_bits);
    let ber = bit_error_rate(&tx_bits, &rx_bits);

    println!("BER: {:.6}", ber);
    println!("BER percentage: {:.2}%", ber * 100.0);
    let evm_value = evm(&tx_symbols, &rx_symbols);

    println!("EVM: {:.2}%", evm_value * 100.0);
    println!("EVM (dB): {:.2} dB", 20.0 * evm_value.log10());
}
