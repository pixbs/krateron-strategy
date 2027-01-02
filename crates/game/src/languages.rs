//! The list of languages, each by its own name in its own letters: who opened a wrong one finds the way back.

use kit::column::Place as Area;
use kit::key::{Form, Key as Cap, State, Touch};
use kit::plate::Told;
use kit::{Picture, Tone, plate, text};

use crate::place::{Frame, Go, Main, Place, Row, Shared, places};
use crate::play::hud::Zones;
use crate::save::Settings;
use crate::scenes::Scene;
use crate::settings;
use crate::space::{Camera, draw_stars};
use crate::words::{self, word};
use crate::{Control, Input, Key, Sound};

/// Free at both ends of a name.
const FREE: i32 = 8;
/// From the screen to the list, and from it to the keys.
const EDGE: i32 = 12;
/// How high a row is where there is room. A finger needs 44 points.
const ROW: [i32; 2] = [24, 34];
/// Large letters above the list, and what is free below them.
const HEAD: i32 = 34;
/// Pictures a second of the star and the night.
const BEAT: f64 = 12.;

/// What can be tapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    /// That of the system.
    System,
    Language(&'static str),
    Back,
}

/// As they stand and as Tab goes through them, the star last.
fn items() -> impl Iterator<Item = Item> {
    let languages = words::own().map(|(language, _)| Item::Language(language));
    [Item::System].into_iter().chain(languages).chain([Item::Back])
}

/// The one that is chosen.
fn chosen(shared: &Shared) -> Item {
    let own = shared.save.settings.language.filter(|language| *language == words::spoken());
    own.map_or(Item::System, Item::Language)
}

/// What a language calls itself, in the form its own readers know: a character can have another one elsewhere.
fn own(language: &str) -> &'static str {
    words::own().find(|(one, _)| *one == language).map_or("", |(_, own)| own)
}

/// Writes or measures in the letters of this language.
fn in_letters<T>(language: &str, work: impl FnOnce(&'static str) -> T) -> T {
    let before = text::speak(language);
    let done = work(own(language));
    text::speak(before);
    done
}

struct Plan {
    /// The middle of the title and the top of its letters, where there is room for it.
    head: Option<[i32; 2]>,
    places: Vec<(Item, Area)>,
}

impl Plan {
    fn of(zones: &Zones) -> Self {
        let star = places(zones, Main::Outside(1), Row::None, &Told::default()).main[0];
        // Lying, the star stands to the right of the list.
        let (width, low) = if zones.upright {
            (zones.width, star[1] - 8)
        } else {
            (star[0] + EDGE, zones.height - zones.bottom.max(EDGE))
        };
        let top = if zones.upright { zones.top + 9 } else { EDGE };
        let least = (44. / zones.points).ceil() as i32;
        let count = words::own().count() as i32;
        let widest = words::own().map(|(language, _)| in_letters(language, |own| text::width(own, false)));
        let widest = widest.max().unwrap_or(0) + 2 * FREE;
        // As few columns as there can be. The first row goes over all of them, so there are two at least.
        let rows = |columns: i32| 1 + (count + columns - 1) / columns;
        let most = ((width - 2 * EDGE) / widest).max(2);
        let fits = |columns: &i32| rows(*columns) * least.max(ROW[0]) + HEAD <= low - top;
        let columns = (2..most).find(fits).unwrap_or(most);
        let rows = rows(columns);
        let has_head = rows * least + HEAD <= low - top;
        let from = if has_head { top + HEAD } else { top };
        let high = ((low - from) / rows).clamp(least, ROW[1].max(least));
        let wide = ((width - 2 * EDGE) / columns).min(140);
        let [x, y] = [(width - columns * wide) / 2, from + (low - from - rows * high) / 2];
        let cell = |i: i32| [x + i / (rows - 1) * wide, y + (1 + i % (rows - 1)) * high, wide, high];
        let places = items().zip(-1..).map(|(item, i)| match item {
            Item::System => (item, [x, y, columns * wide, high]),
            Item::Language(_) => (item, cell(i)),
            Item::Back => (item, star),
        });
        Self { head: has_head.then_some([width / 2, y - HEAD]), places: places.collect() }
    }

    fn at(&self, (x, y): (i32, i32)) -> Option<Item> {
        let hit = |[left, top, width, height]: Area| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        self.places.iter().find(|(_, place)| hit(*place)).map(|(item, _)| *item)
    }
}

/// None: that of the system.
fn language(item: Item) -> Option<&'static str> {
    if let Item::Language(language) = item { Some(language) } else { None }
}

fn keep(shared: &mut Shared, item: Item) {
    shared.save.settings.language = language(item);
    shared.output.save = Some(shared.save.to_string());
}

#[derive(Default)]
pub(crate) struct Languages {
    /// The finger that is down, and what it came down on.
    held: Option<(u32, Option<Item>)>,
    /// Under the pointer, or with the focus of the keys.
    over: Option<Item>,
    go: Option<Go>,
    /// Its words are on their way: `words::lacks`.
    waits: Option<Item>,
    /// They did not come.
    lost: bool,
    /// Seconds since it was opened, for the star and the night.
    time: f64,
}

impl Languages {
    fn tap(&mut self, shared: &mut Shared, item: Item) {
        shared.output.sounds.push(Sound::Tap);
        self.lost = false;
        // Whoever goes on does not wait for the one before.
        if self.waits.take().is_some() {
            words::kept(shared.save.settings.language);
        }
        if item == Item::Back {
            self.go = Some(Go::Back);
            return;
        }
        words::take(language(item));
        if words::lacks().is_some() {
            self.waits = Some(item);
        } else {
            keep(shared, item);
        }
    }

    /// The keyboard goes on by so many, around the end.
    fn step(&mut self, shared: &Shared, by: i32) {
        let items: Vec<Item> = items().collect();
        let now = self.over.unwrap_or_else(|| chosen(shared));
        let at = items.iter().position(|item| *item == now).unwrap_or(0) as i32;
        self.over = Some(items[(at + by).rem_euclid(items.len() as i32) as usize]);
    }

    fn draw(&self, shared: &Shared, zones: &Zones, picture: &mut Picture) {
        draw_stars(picture, &Camera { at: [0.; 2], zoom: 1. }, self.time);
        let plan = Plan::of(zones);
        match plan.head {
            Some([x, y]) if self.lost => {
                text::centred(picture, word!("language.no-net"), x, y + 5, false, Tone::Snow);
            }
            Some([x, y]) => text::centred(picture, word!("key.language"), x, y, true, Tone::Snow),
            None => {}
        }
        let held = self.held.and_then(|(_, item)| item);
        for (item, place) in plan.places {
            let touch = match () {
                () if held == Some(item) || self.waits == Some(item) => Touch::Pressed,
                () if self.over == Some(item) => Touch::Over,
                () => Touch::None,
            };
            let is_chosen = item == chosen(shared);
            let [x, y, width, height] = place;
            let row = [x + 1, y + 1, width - 2, height - 2];
            if item != Item::Back {
                if is_chosen {
                    plate::cut(picture, row, Tone::Snow, 3);
                } else if touch != Touch::None {
                    plate::cut(picture, row, Tone::Shade, 3);
                }
            }
            let [ink, more] =
                if is_chosen { [Tone::Night, Tone::Shade] } else { [Tone::Snow, Tone::Glacier] };
            let line = y + (height - 9) / 2;
            match item {
                // Without a title its words stand here.
                Item::System if self.lost && plan.head.is_none() => {
                    text::line(picture, word!("language.no-net"), x + FREE, line, false, ink);
                }
                Item::System => {
                    let word = word!("language.system");
                    text::line(picture, word, x + FREE, line, false, ink);
                    let end = x + FREE + text::width(word, false) + 4;
                    in_letters(words::system(), |own| {
                        let x = x + width - FREE - text::width(own, false);
                        // The made-up language is too wide for both.
                        if x >= end {
                            text::line(picture, own, x, line, false, more);
                        }
                    });
                }
                Item::Language(language) => {
                    in_letters(language, |own| text::line(picture, own, x + FREE, line, false, ink));
                }
                Item::Back => {
                    let ms = self.time * 1000.;
                    let word = word!("key.back");
                    Cap { word, form: Form::Star, state: State::Next, touch, ms, ..Cap::default() }
                        .draw(picture, place);
                }
            }
        }
    }
}

impl Place for Languages {
    fn input(&mut self, shared: &mut Shared, input: Input) {
        let zones = Zones::new(&shared.screen);
        let under = |x, y| Plan::of(&zones).at(zones.pixel(x, y));
        match input {
            Input::Press { id, x, y } if self.held.is_none() => {
                (self.over, self.held) = (None, Some((id, under(x, y))));
            }
            Input::Release { id, x, y } => {
                let item = self.held.take_if(|(held, _)| *held == id).and_then(|(_, item)| item);
                if let Some(item) = item.filter(|item| under(x, y) == Some(*item)) {
                    self.tap(shared, item);
                }
            }
            Input::Cancel { id } => {
                self.held.take_if(|(held, _)| *held == id);
            }
            Input::Hover { x, y } => self.over = under(x, y),
            Input::Key(Key::Back) => self.tap(shared, Item::Back),
            Input::Key(Key::Next | Key::Down) => self.step(shared, 1),
            Input::Key(Key::Up) => self.step(shared, -1),
            Input::Key(Key::Accept) => {
                if let Some(item) = self.over {
                    self.tap(shared, item);
                }
            }
            _ => {}
        }
    }

    fn frame(&mut self, shared: &mut Shared, seconds: f64, picture: &mut Picture) -> Frame {
        let beat = (self.time * BEAT) as u64;
        self.time += if shared.still { 0. } else { seconds };
        let fresh = shared.stale || (self.time * BEAT) as u64 != beat;
        if fresh {
            self.draw(shared, &Zones::new(&shared.screen), picture);
        }
        let next = (!shared.still).then(|| (1. - (self.time * BEAT).fract()) / BEAT + 1e-4);
        Frame { fresh, next, go: self.go.take() }
    }

    fn controls(&self, shared: &Shared) -> Vec<Control> {
        let name = |item| match item {
            Item::System => words::commas(&[word!("language.system"), own(words::system())]),
            Item::Language(language) => own(language).into(),
            Item::Back => word!("key.back").into(),
        };
        let places = Plan::of(&Zones::new(&shared.screen)).places.into_iter();
        places.map(|(item, place)| Control { name: name(item), place, on: true }).collect()
    }

    fn brought(&mut self, shared: &mut Shared, came: bool) {
        if let Some(item) = self.waits.take() {
            self.lost = !came;
            if came {
                keep(shared, item);
            }
        }
    }

    fn goes_back(&self) -> bool {
        true
    }

    fn said(&self, shared: &Shared) -> Vec<String> {
        let name = |item| {
            let at = items().position(|one| one == item);
            at.map_or(String::new(), |at| self.controls(shared).swap_remove(at).name)
        };
        let focus = self.over.map_or(String::new(), name);
        let title = if self.lost { word!("language.no-net") } else { word!("key.language") };
        vec![focus, title.into(), name(chosen(shared))]
    }
}

pub(crate) const SCENES: &[Scene] = &[
    ("languages", || Box::new(Languages::default())),
    ("languages-no-net", || Box::new(Languages { lost: true, ..Languages::default() })),
    ("languages-chosen", || {
        let settings = Settings { language: Some(words::spoken()), ..Settings::default() };
        settings::with(Box::new(Languages::default()), move |save| save.settings = settings)
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;

    #[test]
    fn all_rows_are_seen_and_have_room_for_a_finger_and_their_words() {
        let widest = words::own().map(|(language, _)| in_letters(language, |own| text::width(own, false)));
        let widest = widest.max().unwrap();
        words::in_each(|| {
            for (width, height, density) in [
                (780, 1688, 2.0),
                (1688, 780, 2.0),
                (1080, 2340, 3.0),
                (2532, 1170, 3.0),
                (640, 1136, 2.0),
                (1136, 640, 2.0),
                (585, 745, 1.0),
                (1640, 2360, 2.0),
                (1440, 900, 1.0),
                (1440, 420, 1.0),
            ] {
                let covered = if height > width { [47.0, 0.0, 34.0, 0.0] } else { [0.0, 0.0, 21.0, 0.0] };
                let mut shared = Shared::new(None);
                shared.screen = Screen { width, height, density, covered };
                let zones = Zones::new(&shared.screen);
                let places = Plan::of(&zones).places;
                for (i, (item, [x, y, wide, high])) in places.iter().enumerate() {
                    let name = format!("{item:?} on {width} x {height} in {}", words::spoken());
                    assert!(*x >= 0 && *y >= zones.top && x + wide <= zones.width, "{name}");
                    assert!(y + high <= zones.height - zones.bottom, "{name}");
                    assert!(*high as f32 * zones.points >= 44.0, "{name}");
                    let apart =
                        |[a, b, w, h]: &Area| x + wide <= *a || a + w <= *x || y + high <= *b || b + h <= *y;
                    assert!(places[..i].iter().all(|(_, other)| apart(other)), "{name}");
                    let word = match item {
                        Item::Back => 0,
                        Item::Language(language) => in_letters(language, |own| text::width(own, false)),
                        Item::System if words::spoken() == "long" => 0,
                        // Beside the widest name.
                        Item::System => text::width(word!("language.system"), false) + widest + 4,
                    };
                    assert!(word + 2 * FREE <= *wide, "{name}: {word} on {wide}");
                    if *item == Item::System {
                        let told = text::width(word!("language.no-net"), false);
                        assert!(told + 2 * FREE <= *wide, "{name}: {told} on {wide}");
                    }
                }
            }
        });
    }

    #[test]
    fn each_language_has_its_own_name_and_its_own_letters_everywhere() {
        words::in_each(|| {
            let mut names: Vec<_> = words::own().map(|(_, own)| own).collect();
            assert!(names.contains(&"English") && names.contains(&"日本語"));
            for (language, own) in words::own() {
                in_letters(language, |own| assert!(own.chars().all(text::has), "{own}"));
                let control = Control { name: own.into(), place: [0; 4], on: true };
                assert_eq!(control.language(), language);
            }
            let sorted = "Bahasa Indonesia, Deutsch, English, Español, Français, Italiano, Polski, Português, Türkçe, \
                          Русский, Українська, 日本語, 한국어, 简体中文, 繁體中文";
            assert_eq!(names.join(", "), sorted);
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), words::own().count());
        });
    }

    #[test]
    fn the_keyboard_begins_at_the_chosen_one_and_goes_around() {
        words::speak("uk");
        let mut shared = Shared::new(None);
        let mut list = Languages::default();
        list.input(&mut shared, Input::Key(Key::Accept));
        assert_eq!(shared.output.save, None);
        list.input(&mut shared, Input::Key(Key::Next));
        assert_eq!(list.said(&shared)[0], "Bahasa Indonesia");
        list.input(&mut shared, Input::Key(Key::Accept));
        assert_eq!((words::spoken(), chosen(&shared)), ("id", Item::Language("id")));
        (0..2).for_each(|_| list.input(&mut shared, Input::Key(Key::Up)));
        assert_eq!(list.over, Some(Item::Back));
    }
}
