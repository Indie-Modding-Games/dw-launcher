mod android;
mod drivers;
mod graphics;
mod probe;
mod software;
mod space;

use super::{parse, Probe};

const NVIDIA: &str = "dwe-check-system 1\nresult=ok\ndetail=\ndevices=2\ngpu=NVIDIA GeForce RTX 2060\n\
                      vendor=0x10de\nkind=discrete\napi=1.4.329\ndriver=NVIDIA 595.99.02\n";

fn probe(text: &str) -> Probe {
    parse(text).expect("a probe")
}
