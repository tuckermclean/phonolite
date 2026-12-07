//! Pins of A04-AC-6's device-free parts (A09 changes `src/oss.rs`): a failing
//! fragment request does not stop `configure`, and the line between an
//! accepted and a refused rate is 1% of the rate asked for.

use phonolite::oss::{configure, Dsp, SNDCTL_DSP_CHANNELS, SNDCTL_DSP_SETFMT, SNDCTL_DSP_SETFRAGMENT, SNDCTL_DSP_SPEED};
use std::io;
use std::os::raw::{c_int, c_ulong};

/// A device that echoes every request, except where told to fail or to
/// answer a rate of its own.
#[derive(Default)]
struct Fake {
    fail_fragment: bool,
    speed: Option<c_int>,
    asked: Vec<c_ulong>,
}

impl Dsp for Fake {
    fn set(&mut self, request: c_ulong, value: c_int) -> io::Result<c_int> {
        self.asked.push(request);
        if request == SNDCTL_DSP_SETFRAGMENT && self.fail_fragment {
            return Err(io::Error::from_raw_os_error(22));
        }
        if request == SNDCTL_DSP_SPEED {
            return Ok(self.speed.unwrap_or(value));
        }
        Ok(value)
    }
}

fn accepted(rate: u32, answer: i64) -> bool {
    let mut d = Fake { speed: Some(answer as c_int), ..Fake::default() };
    configure(&mut d, rate).is_ok()
}

#[test]
fn a04_ac_6_a_failing_fragment_request_does_not_stop_configure() {
    let mut d = Fake { fail_fragment: true, ..Fake::default() };
    assert!(configure(&mut d, 44100).is_ok());
    assert_eq!(d.asked, [SNDCTL_DSP_SETFRAGMENT, SNDCTL_DSP_SETFMT, SNDCTL_DSP_CHANNELS, SNDCTL_DSP_SPEED]);
}

#[test]
fn a04_ac_6_the_rate_line_is_one_percent_of_the_rate_asked() {
    for (rate, edge) in [(44100_i64, 441_i64), (8000, 80)] {
        let r = rate as u32;
        assert!(accepted(r, rate), "{rate} exact");
        assert!(accepted(r, rate - edge), "{rate} - {edge}");
        assert!(accepted(r, rate + edge), "{rate} + {edge}");
        assert!(!accepted(r, rate - edge - 1), "{rate} - {}", edge + 1);
        assert!(!accepted(r, rate + edge + 1), "{rate} + {}", edge + 1);
    }
}
