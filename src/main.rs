mod iq;
mod modulation;

use crate::modulation::qpsk_modulate;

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
    let bits = vec![0, 0, 0, 1, 1, 1, 1, 0];
    let symbols = qpsk_modulate(&bits);

    println!("Bits: {:?}", bits);
    println!("Symbols: {:#?}", symbols);

}
