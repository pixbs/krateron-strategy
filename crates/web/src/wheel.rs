//! A browser does not say whether a wheel turns or two fingers slide on a trackpad. It is told from the numbers.

/// What a browser tells of it, to the right and down.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Event {
    /// Points, or lines.
    pub delta: [f64; 2],
    /// `wheelDeltaX` and `wheelDeltaY`: the other way round, and 120 for a notch.
    pub old: [f64; 2],
    pub lines: bool,
    /// With `ctrlKey`: that is how a browser tells that two fingers pinch.
    pub pinch: bool,
    /// Milliseconds, on any clock.
    pub time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Meant {
    /// Up is nearer.
    Notches(f64),
    /// The planet goes along, by so many points to the right and down.
    Slide([f64; 2]),
}

/// So long after an event the next one may come from another device.
const PAUSE: f64 = 250.;
/// A notch of a wheel in points and in lines, and of two fingers that pinch.
const NOTCH: f64 = 100.;
const LINES: f64 = 3.;
const PINCH: f64 = 15.;

#[derive(Debug, Default)]
pub(crate) struct Wheel {
    /// It is a trackpad, and that stays so until the fingers rest.
    is_pad: bool,
    time: f64,
}

impl Wheel {
    pub fn means(&mut self, event: Event) -> Meant {
        let [right, down] = event.delta;
        if event.pinch {
            // A mouse with the key held goes by one notch.
            return Meant::Notches((-down / PINCH).clamp(-1., 1.));
        }
        self.is_pad &= event.time - self.time < PAUSE;
        self.is_pad |= event.is_pad();
        self.time = event.time;
        match self.is_pad {
            true => Meant::Slide([-right, -down]),
            false => Meant::Notches(-down / if event.lines { LINES } else { NOTCH }),
        }
    }
}

impl Event {
    /// Whether only a trackpad tells such numbers. Unsure: it is a mouse.
    fn is_pad(&self) -> bool {
        let [right, down] = self.delta.map(f64::abs);
        let (delta, old) = if down < right { (right, self.old[0].abs()) } else { (down, self.old[1].abs()) };
        if self.lines || old == 0. {
            return false;
        }
        // No wheel goes two ways at once.
        if right > 0. && down > 0. {
            return true;
        }
        // On a Mac a trackpad tells whole points and three times as many. A mouse there tells 4.000244 points a notch.
        let is_whole = delta.fract() == 0.;
        let speeds_up = !is_whole && (delta - delta.round()).abs() < 0.01;
        if is_whole && old == 3. * delta {
            return true;
        }
        // The finest wheels have an eighth of a notch.
        !speeds_up && old % 15. != 0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Events 16 ms apart, as `deltaX, deltaY, wheelDeltaX, wheelDeltaY`.
    fn meant(events: &[[f64; 4]]) -> Vec<Meant> {
        let mut wheel = Wheel::default();
        let event = |(i, [x, y, old_x, old_y]): (usize, &[f64; 4])| Event {
            delta: [*x, *y],
            old: [*old_x, *old_y],
            time: 9000. + 16. * i as f64,
            ..Event::default()
        };
        events.iter().enumerate().map(event).map(|event| wheel.means(event)).collect()
    }

    #[test]
    fn a_trackpad_slides() {
        let pads: [&[[f64; 4]]; 4] = [
            // Chrome and Safari on a Mac; the third one looks like a notch.
            &[[0., 1., 0., -3.], [0., 12., 0., -36.], [0., 40., 0., -120.], [-2., 31., 6., -93.]],
            // It begins with what looks like a notch.
            &[[0., -40., 0., 120.], [0., -22., 0., 66.]],
            // Chrome on Windows, at 100 and at 125 %.
            &[[0., 2., 0., -2.], [3., 17., -3., -17.], [0., 120., 0., -120.]],
            &[[0., -1.6, 0., 1.], [0., -8.8, 0., 8.], [0., -24., 0., 24.]],
        ];
        for events in pads {
            for (meant, [x, y, ..]) in meant(events).into_iter().zip(events) {
                assert_eq!(meant, Meant::Slide([-x, -y]), "{events:?}");
            }
        }
    }

    #[test]
    fn a_wheel_with_notches_zooms() {
        let wheels: [&[[f64; 4]]; 5] = [
            // Chrome on Windows, one notch and three at once; at 150 %; Chrome on Linux.
            &[[0., 100., 0., -120.], [0., -300., 0., 360.]],
            &[[0., 66.666_664, 0., -120.]],
            &[[0., 120., 0., -120.], [0., -53., 0., 120.]],
            // A Mac, where a quick wheel speeds up: Chrome and Safari.
            &[[0., 4.000_244_140_625, 0., -120.], [0., 20.001_220_703_125, 0., -240.]],
            &[[0., 4.000_244_140_625, 0., -12.], [0., 8.000_488_281_25, 0., -24.]],
        ];
        for events in wheels {
            for (meant, [_, y, ..]) in meant(events).into_iter().zip(events) {
                assert_eq!(meant, Meant::Notches(-y / 100.), "{events:?}");
            }
        }
        let firefox = Event { delta: [0., 3.], old: [0., -120.], lines: true, ..Event::default() };
        assert_eq!(Wheel::default().means(firefox), Meant::Notches(-1.));
        let unsure = Event { delta: [0., 7.], ..Event::default() };
        assert_eq!(Wheel::default().means(unsure), Meant::Notches(-0.07));
    }

    #[test]
    fn two_fingers_that_pinch_zoom_and_then_slide_again() {
        let mut wheel = Wheel::default();
        let pad = Event { delta: [1., 5.], old: [-3., -15.], ..Event::default() };
        assert_eq!(wheel.means(pad), Meant::Slide([-1., -5.]));
        let pinch = Event { delta: [0., -3.], old: [0., 9.], pinch: true, time: 20., ..Event::default() };
        assert_eq!(wheel.means(pinch), Meant::Notches(0.2));
        let notch = |time| Event { delta: [0., 100.], old: [0., -120.], time, ..Event::default() };
        assert_eq!(wheel.means(notch(100.)), Meant::Slide([0., -100.]), "the fingers are still there");
        assert_eq!(wheel.means(notch(900.)), Meant::Notches(-1.), "a mouse, after a pause");
    }
}
