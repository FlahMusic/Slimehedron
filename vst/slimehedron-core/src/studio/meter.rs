//! The meter: how many 16ths a bar has, and, for a bar that is not 4/4, the drum skeleton and the bass figure.
//!
//! The site's own meters (3/4, 6/8, 5/4, 7/8, 9/8: `SIGS`, `PATTERNS`, `BASSPAT` in index.html) are copied note for note.
//! Any other meter a DAW can be set to gets the same kind of skeleton, built from its groups: quarter-note meters in
//! groups of two beats (a three at the end when the count is odd: kick on the group's 1, snare on its last beat), eighth-
//! and sixteenth-note meters in groups of two and three pulses (all threes when it divides by three: 6/8, 12/8, 15/8;
//! else twos with a three at the end, the Balkan way: 5/8 = 2+3, 7/8 = 2+2+3, 11/8 = 2+2+2+2+3), the kick on each group
//! but the last, the snare on the last (two groups: kick, snare; four threes: kick snare kick snare).

/// the most 16ths a bar may have (a u64 holds a bar's steps)
pub const MAX_STEPS: i64 = 64;

/// the override menu: index 0 follows the DAW
pub const FIXED: [(u32, u32); 10] = [(4, 4), (3, 4), (6, 8), (5, 4), (7, 8), (9, 8), (12, 8), (2, 4), (5, 8), (7, 4)];
pub const NAMES: [&str; 11] = ["follow the DAW", "4/4", "3/4", "6/8", "5/4", "7/8", "9/8", "12/8", "2/4", "5/8", "7/4"];

/// a bass note of the figure: the chord's root, its fifth (4 degrees up) or the root an octave up
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tok {
    Root,
    Fifth,
    Octave,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meter {
    pub num: u32,
    pub den: u32,
    /// 16ths a bar
    pub steps: i64,
    /// steps (bit i = step i) the kit's low, middle and high voice play; the accented highs
    pub lo: u64,
    pub mid: u64,
    pub hi: u64,
    pub acc: u64,
    /// the bass figure: a note on each step that has one
    pub bass: [Option<Tok>; MAX_STEPS as usize],
}

fn bits(steps: &[i64]) -> u64 {
    steps.iter().filter(|&&s| (0..MAX_STEPS).contains(&s)).fold(0, |m, &s| m | 1 << s)
}

impl Meter {
    pub fn new(num: u32, den: u32) -> Meter {
        let den = match den {
            1 | 2 | 4 | 8 | 16 => den,
            d if d > 16 => 16,
            _ => 4,
        };
        let num = num.clamp(1, 64);
        let steps = ((num as i64) * 16 / den as i64).clamp(2, MAX_STEPS);
        let mut m = Meter { num, den, steps, lo: 0, mid: 0, hi: 0, acc: 1, bass: [None; MAX_STEPS as usize] };
        let evens: Vec<i64> = (0..steps).step_by(2).collect();
        let set_bass = |m: &mut Meter, fig: &[(i64, Tok)]| {
            for &(s, t) in fig {
                if s < steps {
                    m.bass[s as usize] = Some(t);
                }
            }
        };
        use Tok::*;
        // the site's meters, verbatim
        match (num, den) {
            (3, 4) => {
                m.lo = bits(&[0]);
                m.mid = bits(&[4, 8]);
                m.hi = bits(&evens);
                set_bass(&mut m, &[(0, Root), (4, Fifth), (8, Octave)]);
                return m;
            }
            (6, 8) => {
                m.lo = bits(&[0]);
                m.mid = bits(&[6]);
                m.hi = bits(&evens);
                m.acc = bits(&[0, 6]);
                set_bass(&mut m, &[(0, Root), (6, Fifth)]);
                return m;
            }
            (5, 4) => {
                m.lo = bits(&[0, 12]);
                m.mid = bits(&[8, 16]);
                m.hi = bits(&evens);
                set_bass(&mut m, &[(0, Root), (8, Root), (12, Fifth), (16, Octave)]);
                return m;
            }
            (7, 8) | (9, 8) => {
                // 2+2+3 and 2+2+2+3: the kick on the short groups, the snare on the long one; the site's fallback bass
                let lo: Vec<i64> = (0..steps - 6).step_by(4).collect();
                m.lo = bits(&lo);
                m.mid = bits(&[steps - 6]);
                m.hi = bits(&evens);
                m.acc = bits(&(0..steps - 2).step_by(4).collect::<Vec<_>>());
                let fig: Vec<(i64, Tok)> = (0..steps).step_by(4).map(|s| (s, if s % 8 == 0 { Root } else { Fifth })).collect();
                set_bass(&mut m, &fig);
                return m;
            }
            _ => {}
        }
        // any other meter: its groups
        let (unit, pulses) = if den <= 4 { (4, steps / 4) } else { (16 / den as i64, steps / (16 / den as i64)) };
        let unit = unit.max(1);
        let groups: Vec<i64> = if den <= 4 {
            // beats, in twos (a three at the end when odd)
            let mut g = vec![2; (pulses / 2) as usize];
            if pulses % 2 == 1 {
                if let Some(l) = g.last_mut() {
                    *l = 3;
                } else {
                    g.push(1);
                }
            }
            g
        } else if pulses >= 6 && pulses % 3 == 0 {
            vec![3; (pulses / 3) as usize]
        } else {
            let mut g = vec![2; (pulses / 2) as usize];
            if pulses % 2 == 1 {
                if let Some(l) = g.last_mut() {
                    *l = 3;
                } else {
                    g.push(1);
                }
            }
            g
        };
        let mut starts = vec![];
        let mut at = 0;
        for &g in &groups {
            starts.push(at);
            at += g * unit;
        }
        let (mut lo, mut mid, mut fig) = (vec![], vec![], vec![]);
        if den <= 4 {
            // each group of beats: kick on its 1, snare on its last beat; the bass on the root, then the fifth
            for (i, (&s, &g)) in starts.iter().zip(&groups).enumerate() {
                lo.push(s);
                if g > 1 {
                    mid.push(s + (g - 1) * unit);
                }
                fig.push((s, if i % 2 == 0 { Root } else { Fifth }));
            }
        } else {
            let n = starts.len();
            for (i, &s) in starts.iter().enumerate() {
                let snare = match n {
                    1 => false,
                    2 => i == 1,
                    4 if groups.iter().all(|&g| g == 3) => i % 2 == 1,
                    _ => i == n - 1,
                };
                if snare {
                    mid.push(s);
                } else {
                    lo.push(s);
                }
                fig.push((s, if i == 0 { Root } else if snare { Fifth } else { Root }));
            }
        }
        m.lo = bits(&lo);
        m.mid = bits(&mid);
        m.hi = bits(&evens);
        m.acc = bits(&starts);
        set_bass(&mut m, &fig);
        m
    }
    /// the band's own 16-step grid (4/4, and 2/2, the same bar counted in halves)
    pub fn four(&self) -> bool {
        self.steps == 16 && self.den <= 4
    }
    pub fn has(mask: u64, step: i64) -> bool {
        (0..MAX_STEPS).contains(&step) && mask >> step & 1 == 1
    }
    /// steps from `step` to the figure's next bass note (wrapping into the next bar): how long a bass note rings
    pub fn bass_gap(&self, step: i64) -> i64 {
        let mut g = 1;
        while g < self.steps {
            if self.bass[((step + g) % self.steps) as usize].is_some() {
                break;
            }
            g += 1;
        }
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn on(mask: u64) -> Vec<i64> {
        (0..MAX_STEPS).filter(|&s| Meter::has(mask, s)).collect()
    }
    #[test]
    fn the_sites_meters_note_for_note() {
        let w = Meter::new(3, 4);
        assert_eq!((w.steps, on(w.lo), on(w.mid)), (12, vec![0], vec![4, 8]));
        let c = Meter::new(6, 8);
        assert_eq!((c.steps, on(c.lo), on(c.mid), on(c.acc)), (12, vec![0], vec![6], vec![0, 6]));
        assert_ne!(w, c, "3/4 and 6/8 are different bars");
        let f = Meter::new(5, 4);
        assert_eq!((f.steps, on(f.lo), on(f.mid)), (20, vec![0, 12], vec![8, 16]));
        let s = Meter::new(7, 8);
        assert_eq!((s.steps, on(s.lo), on(s.mid), on(s.acc)), (14, vec![0, 4], vec![8], vec![0, 4, 8]));
        let n = Meter::new(9, 8);
        assert_eq!((n.steps, on(n.lo), on(n.mid), on(n.acc)), (18, vec![0, 4, 8], vec![12], vec![0, 4, 8, 12]));
        assert_eq!(c.bass[6], Some(Tok::Fifth));
        assert_eq!(c.bass_gap(0), 6);
        assert!(Meter::new(4, 4).four() && Meter::new(2, 2).four() && !Meter::new(8, 8).four());
    }
    #[test]
    fn every_meter_a_daw_can_set_has_a_bar_that_plays() {
        for den in [2u32, 4, 8, 16] {
            for num in 1..=19u32 {
                let m = Meter::new(num, den);
                assert_eq!(m.steps, ((num * 16 / den) as i64).clamp(2, 64), "{}/{}", num, den);
                assert!(Meter::has(m.lo, 0), "{}/{} no kick on 1", num, den);
                assert!(m.bass[0].is_some(), "{}/{} no bass on 1", num, den);
                assert!(m.hi != 0);
                for s in on(m.lo | m.mid | m.hi | m.acc) {
                    assert!(s < m.steps, "{}/{} hit past the bar at {}", num, den, s);
                }
            }
        }
        let t = Meter::new(12, 8);
        assert_eq!((on(t.lo), on(t.mid)), (vec![0, 12], vec![6, 18]));
        let e = Meter::new(11, 8);
        assert_eq!((on(e.lo), on(e.mid)), (vec![0, 4, 8, 12], vec![16]));
        let two = Meter::new(2, 4);
        assert_eq!((two.steps, on(two.lo), on(two.mid)), (8, vec![0], vec![4]));
        let sev = Meter::new(7, 4);
        assert_eq!((sev.steps, on(sev.lo), on(sev.mid)), (28, vec![0, 8, 16], vec![4, 12, 24]));
    }
}
