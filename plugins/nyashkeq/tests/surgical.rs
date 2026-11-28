//! Narrow bands (notches, Q 20-40 bells, a 96 dB/oct cut) play exactly what the display draws in
//! every phase mode: Zero Latency the digital filters, Natural Phase the analog curve, Linear Phase
//! what its kernel at the chosen Resolution really does (shallower low down at a low Resolution).
use nyashkeq::conv::linear_played;
use nyashkeq::engine::{BandIn, Engine, Settings};
use nyashkeq::filters::{analog, Cascade, Shape, Slope, Spec};
use nyashkeq::params::{PMode, Res};
use std::f64::consts::PI;
const FS: f64 = 48000.0;
fn band(shape: Shape, slope: Slope, f: f64, g: f64, q: f64) -> BandIn {
    BandIn { used: true, spec: Spec { shape, slope, freq: f, gain_db: g, q, gq: false }, ..Default::default() }
}
fn sine_gain(e: &mut Engine, f: f64) -> f64 {
    // long enough for a Q 30 band at 60 Hz to settle
    let n = (FS * 2.5) as usize + e.latency();
    let (mut ei, mut eo) = (0.0f64, 0.0f64);
    let start = n - (FS * 0.8) as usize;
    for i in 0..n {
        let x = (2.0 * PI * f * i as f64 / FS).sin() as f32;
        let y = e.process([x, x], [0.0, 0.0]);
        if i >= start {
            ei += (x as f64).powi(2);
            eo += (y[0] as f64).powi(2);
        }
    }
    10.0 * (eo / ei + 1e-30).log10()
}
#[test]
fn narrow_bands_play_what_is_drawn() {
    let cases = [
        (band(Shape::Notch, Slope::S12, 60.0, 0.0, 30.0), vec![59.0, 61.0, 66.0]),
        (band(Shape::Notch, Slope::S12, 1000.0, 0.0, 30.0), vec![990.0, 1000.0, 1017.0]),
        (band(Shape::Bell, Slope::S12, 80.0, -12.0, 20.0), vec![78.0, 80.0, 85.0]),
        (band(Shape::Bell, Slope::S12, 3000.0, -18.0, 40.0), vec![2980.0, 3000.0, 3075.0]),
        (band(Shape::LowCut, Slope::S96, 30.0, 0.0, 0.71), vec![25.0, 30.0, 35.0]),
    ];
    let mut bad = Vec::new();
    for (b, fr) in &cases {
        let a = analog(&b.spec);
        let dig = Cascade::from_analog(&a, FS);
        for (mode, res) in [(PMode::Zero, Res::Medium), (PMode::Natural, Res::Medium), (PMode::Linear, Res::Low), (PMode::Linear, Res::High), (PMode::Linear, Res::Max)] {
            let mut s = Settings { pmode: mode, res, ..Default::default() };
            s.bands[0] = *b;
            for &f in fr {
                let mut e = Engine::new(FS, 2);
                e.set_offline(true);
                e.prime(&s);
                e.set(&s);
                let g = sine_gain(&mut e, f);
                let want = match mode {
                    PMode::Zero => dig.db(f, FS),
                    PMode::Natural => a.db(f),
                    PMode::Linear => 20.0 * linear_played(f, FS, res.n48(), &|x| a.mag(x)).max(1e-15).log10(),
                };
                // (the bottom of a notch, -100 dB and more, only has to be deep)
                if (g - want).abs() > 0.1 && !(want < -60.0 && g < -60.0) {
                    bad.push(format!("{:?} {} Hz {mode:?}/{res:?} at {f} Hz: plays {g:.2} dB, drawn {want:.2}", b.spec.shape, b.spec.freq));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
