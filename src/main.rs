fn message_to_bits(message: &str) -> Vec<u8> {
    let mut bit: Vec<u8> = Vec::with_capacity(message.len() * 8);
    for byte in message.as_bytes(){
        for i in (0..8).rev(){
            bit.push((byte >> i ) & 1);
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
    String::from_utf8(bytes).unwrap();
}

fn main() {
    let bits = message_to_bits("A");
    println!("{:?}", bits);

}
