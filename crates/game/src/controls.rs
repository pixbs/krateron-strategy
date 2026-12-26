//! What can be pressed, with a name in words: for screen readers, keyboards and tests.

#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub name: String,
    /// Left, top, width, height in pixels of the picture.
    pub place: [i32; 4],
    pub on: bool,
}
