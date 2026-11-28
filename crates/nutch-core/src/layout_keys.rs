//! Telling a keyboard layout switch made with keys (Win+Space, Alt+Shift,
//! Ctrl+Shift) from other uses of the same keys, such as a window manager's
//! Alt bindings. Pure: fed the keys going down and up.

/// The keys that matter here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Win,
    Alt,
    Shift,
    Ctrl,
    Space,
    Other,
    /// Not a real key: the "mask" key Windows (and tools such as PowerToys)
    /// send so that releasing Win or Alt after a shortcut does not open the
    /// Start menu or a menu bar. It must not end a combination.
    Mask,
}

/// Follows the held modifiers and whether a switch combination was pressed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Combo {
    win: bool,
    alt: bool,
    shift: bool,
    ctrl: bool,
    /// A switch combination was pressed and has not been released yet.
    armed: bool,
}

impl Combo {
    /// A key went down (also its auto-repeat).
    pub fn down(&mut self, key: Key) {
        match key {
            Key::Mask => return,
            Key::Space if self.win => self.armed = true,
            Key::Shift if self.alt || self.ctrl => self.armed = true,
            Key::Alt | Key::Ctrl if self.shift => self.armed = true,
            // Alt+Shift+Tab and the like are not a switch.
            Key::Other | Key::Space => self.armed = false,
            _ => {}
        }
        self.hold(key, true);
    }

    /// A key went up. True when this is the first release after a switch
    /// combination was pressed. Windows does not always report the release of
    /// Win after its own Win+Space, so the caller does not wait to see it: it
    /// waits until no modifier is physically held before reading the layout,
    /// since Windows applies a Win+Space switch only when Win goes up.
    pub fn up(&mut self, key: Key) -> bool {
        self.hold(key, false);
        let switched = self.armed && key != Key::Other && key != Key::Mask;
        if switched {
            self.armed = false;
        }
        switched
    }

    /// Whether a switch combination is pressed and not yet released.
    pub fn armed(&self) -> bool {
        self.armed
    }

    fn hold(&mut self, key: Key, down: bool) {
        match key {
            Key::Win => self.win = down,
            Key::Alt => self.alt = down,
            Key::Shift => self.shift = down,
            Key::Ctrl => self.ctrl = down,
            Key::Space | Key::Other | Key::Mask => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Key::*;
    use super::*;

    /// Plays `keys` (`true` = down) and says which releases count.
    fn play(keys: &[(Key, bool)]) -> Vec<bool> {
        let mut combo = Combo::default();
        keys.iter()
            .filter_map(|&(key, down)| {
                if down {
                    combo.down(key);
                    None
                } else {
                    Some(combo.up(key))
                }
            })
            .collect()
    }

    #[test]
    fn switch_combinations_count() {
        // It counts at the first release of the combination.
        assert_eq!(
            play(&[(Win, true), (Space, true), (Space, false), (Win, false)]),
            [true, false]
        );
        assert_eq!(
            play(&[(Win, true), (Space, true), (Win, false), (Space, false)]),
            [true, false]
        );
        assert_eq!(
            play(&[(Alt, true), (Shift, true), (Shift, false), (Alt, false)]),
            [true, false]
        );
        assert_eq!(
            play(&[(Shift, true), (Alt, true), (Alt, false), (Shift, false)]),
            [true, false]
        );
        assert_eq!(
            play(&[(Ctrl, true), (Shift, true), (Ctrl, false), (Shift, false)]),
            [true, false]
        );
        // Win's release never seen: the combination is not left pending, so a
        // later key cannot spoil the next one.
        assert_eq!(
            play(&[
                (Win, true),
                (Space, true),
                (Space, false),
                (Other, true),
                (Other, false)
            ]),
            [true, false]
        );
        // Windows' mask key does not count as a release or cancel it.
        assert_eq!(
            play(&[
                (Win, true),
                (Space, true),
                (Mask, true),
                (Mask, false),
                (Space, false),
                (Win, false)
            ]),
            [false, true, false]
        );
        // Win held for several presses of Space: each press counts.
        assert_eq!(
            play(&[
                (Win, true),
                (Space, true),
                (Space, false),
                (Space, true),
                (Space, false),
                (Win, false)
            ]),
            [true, true, false]
        );
    }

    #[test]
    fn other_uses_do_not() {
        // A window manager's Alt+1.
        assert_eq!(
            play(&[(Alt, true), (Other, true), (Other, false), (Alt, false)]),
            [false, false]
        );
        // A lone modifier.
        assert_eq!(
            play(&[(Alt, true), (Alt, false), (Shift, true), (Shift, false)]),
            [false, false]
        );
        // Typing a capital, or a space.
        assert_eq!(
            play(&[(Shift, true), (Other, true), (Other, false), (Shift, false)]),
            [false, false]
        );
        assert_eq!(play(&[(Space, true), (Space, false)]), [false]);
        // Alt+Shift+Tab.
        assert_eq!(
            play(&[
                (Alt, true),
                (Shift, true),
                (Other, true),
                (Other, false),
                (Shift, false),
                (Alt, false)
            ]),
            [false, false, false]
        );
    }
}
