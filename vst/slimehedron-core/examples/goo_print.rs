//! A fingerprint of the tank with its goo: 3000 ticks at 200 bpm, seed 5, every drop's and every note's bits hashed.
//! The goo test pins it (tank/tests.rs), so the goo is the one it was before it could be spread over the blocks.
use slimehedron_core::tank::{Clock, Tank, TankSettings};
fn main() {
    let mut t = Tank::new(TankSettings::default(), 5);
    let mut h: u64 = 0xcbf29ce484222325;
    let mut mix = |v: u64| { h ^= v; h = h.wrapping_mul(0x100000001b3); };
    for i in 0..3000u64 {
        let hits: Vec<String> = t.tick(&Clock { now_ms: i as f64 * 1000.0 / 60.0, bpm: 200.0, playing: true }).iter().map(|x| format!("{:?}", x)).collect();
        for s in hits { for b in s.bytes() { mix(b as u64); } }
        for p in t.goo().drops() { for v in [p.x, p.y, p.z, p.vx, p.vy, p.vz, p.r] { mix(v.to_bits()); } }
    }
    println!("{} drops, fingerprint {:016x}", t.goo().drops().len(), h);
}
