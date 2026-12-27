use crate::iq::IQ;
use rand_distr::{Normal, Distribution};

pub fn add_awgn(symbols: &[IQ], sigma: f64) -> Vec<IQ> {
    let mut channel: Vec<IQ> = Vec::with_capacity(symbols.len());
    let mut rng = rand::rng();
    let normal = Normal::new(0.0, sigma).unwrap();
    for symbol in symbols {
        let iq = IQ { 
            i:  symbol.i + normal.sample(&mut rng), 
            q:  symbol.q + normal.sample(&mut rng) 
        };

        channel.push(iq);
    }
    
    channel   
}