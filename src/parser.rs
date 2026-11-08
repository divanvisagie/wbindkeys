use crate::layout::{Found, Layout, Modifier};
use crate::tracker::Observed;
use xkbcommon::xkb::{self, Keysym};

/// Linux key codes. Keys in bindings are looked up in the keyboard layout,
/// so these are only used for mouse buttons and scrolls, for modifiers a
/// layout doesn't have, and in tests.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum Keys {
    A = 0x1E,
    B = 0x30,
    C = 0x2E,
    D = 0x20,
    E = 0x12,
    F = 0x21,
    G = 0x22,
    H = 0x23,
    I = 0x17,
    J = 0x24,
    K = 0x25,
    L = 0x26,
    M = 0x32,
    N = 0x31,
    O = 0x18,
    P = 0x19,
    Q = 0x10,
    R = 0x13,
    S = 0x1F,
    T = 0x14,
    U = 0x16,
    V = 0x2F,
    W = 0x11,
    X = 0x2D,
    Y = 0x15,
    Z = 0x2C,
    BackTick = 0x29,
    Num0 = 0x0B,
    Num1 = 0x02,
    Num2 = 0x03,
    Num3 = 0x04,
    Num4 = 0x05,
    Num5 = 0x06,
    Num6 = 0x07,
    Num7 = 0x08,
    Num8 = 0x09,
    Num9 = 0x0A,
    Escape = 0x01,
    F1 = 0x3B,
    F2 = 0x3C,
    F3 = 0x3D,
    F4 = 0x3E,
    F5 = 0x3F,
    F6 = 0x40,
    F7 = 0x41,
    F8 = 0x42,
    F9 = 0x43,
    F10 = 0x44,
    F11 = 0x57,
    F12 = 0x58,
    LeftCtrl = 0x1D,
    LeftShift = 0x2A,
    LeftMod = 0x7D,
    LeftAlt = 0x38,
    RightCtrl = 0x61,
    RightShift = 0x36,
    RightMod = 0x7e,
    RightAlt = 0x64,
    Space = 0x39,
    Enter = 0x1C,
    Backspace = 0x0E,
    Tab = 0x0F,
    Up = 0x67,
    Down = 0x6C,
    Left = 0x69,
    Right = 0x6A,
    Insert = 0x6E,
    Delete = 0x6F,
    Home = 0x66,
    End = 0x6B,
    PageUp = 0x68,
    PageDown = 0x6D,
    Comma = 0x33,
    Period = 0x34,
    /// The extra key next to left Shift on ISO keyboards (KEY_102ND)
    LessGreater = 0x56,
    Slash = 0x35,
    LeftSquare = 0x1a,
    RightSquare = 0x1b,
    SemiColon = 0x27,
    Quote = 0x28,
    BackSlash = 0x2b,
    Dash = 0x0c,
    Equal = 0x0d,
    Mouse1 = 0x110,
    Mouse2 = 0x111,
    Mouse3 = 0x112,
    Mouse4 = 0x113,
    Mouse5 = 0x114,
    Mouse6 = 0x115,
    Mouse7 = 0x116,
    Mouse8 = 0x117,
    Mouse9 = 0x118,
    Mouse10 = 0x119,
    ScrollLeft = 0x996,
    ScrollRight = 0x997,
    ScrollUp = 0x998,
    ScrollDown = 0x999,
    }

/// One part of a binding as written, before it is looked up in a layout.
enum Name {
    /// ALT, CTRL, SHIFT, MOD or ALTGR: every key that acts as that modifier
    Modifier(Modifier),
    /// LEFTALT and friends: the key that types that keysym, or the usual
    /// key when the layout has none
    OneSided(Keysym, Keys),
    /// Any other key, by the keysym it types
    Keysym(Keysym, String),
    /// Mouse buttons and scrolls, which have no layout
    Pointer(Keys),
}

/// The key that sets a binding off.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// A character or named key, matched by what the pressed key types.
    /// `elsewhere` is where a later layout types it, for characters the
    /// first layout doesn't have.
    Typed { keysym: Keysym, elsewhere: Option<Found> },
    /// A mouse button or scroll
    Pointer(u32),
    /// None: the binding is only modifiers, pressed in any order
    Modifiers,
}

/// A binding looked up in a layout: the keys to hold, and what sets it off.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    /// The key codes that can satisfy each held part, e.g. both Alt keys for ALT
    pub held: Vec<Vec<u32>>,
    pub target: Target,
}

impl Parsed {
    /// How many keys the binding accepts, so the most specific binding can
    /// win when several match.
    pub fn choices(&self) -> usize {
        self.held.iter().map(Vec::len).sum()
    }
}

/// Parses a binding like "ALT+T" into the keys to hold and the key that sets
/// it off, looking names up in the keyboard layout. Characters and named keys
/// are matched by what the pressed key types (see `match_rank`), so a binding
/// means what the user sees. `ALT`, `CTRL`, `SHIFT`, `MOD` and `ALTGR` accept
/// every key that acts as that modifier.
pub fn parse_binding(binding: &str, layout: &Layout) -> Result<Parsed, String> {
    let mut held: Vec<Vec<u32>> = Vec::new();
    let mut targets: Vec<(Name, String)> = Vec::new();

    for token in binding.split('+') {
        match name(token)? {
            Name::Modifier(modifier) => held.push(sorted(modifier_keys(layout, modifier))),
            Name::OneSided(keysym, usual) => held.push(sorted(match layout.find(keysym) {
                Some(found) => found.keys,
                None => vec![usual as u32],
            })),
            other => targets.push((other, token.to_string())),
        }
    }

    // SPACE can be held like a modifier when there's another key to press.
    if targets.len() > 1 {
        let (spaces, others): (Vec<_>, Vec<_>) =
            targets.into_iter().partition(|(name, _)| matches!(name, Name::Keysym(Keysym::space, _)));
        for _ in &spaces {
            held.push(sorted(layout.find(Keysym::space).map(|found| found.keys).unwrap_or_default()));
        }
        targets = others;
    }

    let target = match targets.len() {
        0 => Target::Modifiers,
        1 => match targets.pop().unwrap().0 {
            Name::Pointer(key) => Target::Pointer(key as u32),
            Name::Keysym(keysym, shown) => {
                let found = layout.find(keysym).ok_or_else(|| {
                    format!("no key types {} in your keyboard layout ({})", shown, layout.names().join(", "))
                })?;
                Target::Typed { keysym, elsewhere: (found.layout > 0).then_some(found) }
            }
            Name::Modifier(_) | Name::OneSided(..) => unreachable!(),
        },
        _ => {
            let names: Vec<_> = targets.iter().map(|(_, token)| token.as_str()).collect();
            return Err(format!(
                "a binding can only have one key besides modifiers and SPACE, not {}",
                names.join(" and ")
            ));
        }
    };
    Ok(Parsed { held, target })
}

/// What a token in a binding names, case-insensitively.
fn name(token: &str) -> Result<Name, String> {
    let upper = token.to_uppercase();
    let keysym = |sym: Keysym| Ok(Name::Keysym(sym, token.to_string()));
    match upper.as_str() {
        "ALT" => Ok(Name::Modifier(Modifier::Alt)),
        "CTRL" => Ok(Name::Modifier(Modifier::Ctrl)),
        "SHIFT" => Ok(Name::Modifier(Modifier::Shift)),
        "MOD" => Ok(Name::Modifier(Modifier::Super)),
        "ALTGR" => Ok(Name::Modifier(Modifier::AltGr)),
        "LEFTALT" => Ok(Name::OneSided(Keysym::Alt_L, Keys::LeftAlt)),
        "RIGHTALT" => Ok(Name::OneSided(Keysym::Alt_R, Keys::RightAlt)),
        "LEFTCTRL" => Ok(Name::OneSided(Keysym::Control_L, Keys::LeftCtrl)),
        "RIGHTCTRL" => Ok(Name::OneSided(Keysym::Control_R, Keys::RightCtrl)),
        "LEFTSHIFT" => Ok(Name::OneSided(Keysym::Shift_L, Keys::LeftShift)),
        "RIGHTSHIFT" => Ok(Name::OneSided(Keysym::Shift_R, Keys::RightShift)),
        "LEFTMOD" => Ok(Name::OneSided(Keysym::Super_L, Keys::LeftMod)),
        "RIGHTMOD" => Ok(Name::OneSided(Keysym::Super_R, Keys::RightMod)),
        "ESCAPE" => keysym(Keysym::Escape),
        "ENTER" => keysym(Keysym::Return),
        "BACKSPACE" => keysym(Keysym::BackSpace),
        "TAB" => keysym(Keysym::Tab),
        "SPACE" => keysym(Keysym::space),
        "UP" => keysym(Keysym::Up),
        "DOWN" => keysym(Keysym::Down),
        "LEFT" => keysym(Keysym::Left),
        "RIGHT" => keysym(Keysym::Right),
        "HOME" => keysym(Keysym::Home),
        "END" => keysym(Keysym::End),
        "PAGEUP" => keysym(Keysym::Prior),
        "PAGEDOWN" => keysym(Keysym::Next),
        "INSERT" => keysym(Keysym::Insert),
        "DELETE" => keysym(Keysym::Delete),
        "BACKTICK" => keysym(Keysym::grave),
        "COMMA" => keysym(Keysym::comma),
        "PERIOD" => keysym(Keysym::period),
        "SLASH" => keysym(Keysym::slash),
        "BACKSLASH" => keysym(Keysym::backslash),
        "SEMICOLON" => keysym(Keysym::semicolon),
        "QUOTE" => keysym(Keysym::apostrophe),
        "DASH" => keysym(Keysym::minus),
        "EQUAL" => keysym(Keysym::equal),
        "LEFTSQUARE" => keysym(Keysym::bracketleft),
        "RIGHTSQUARE" => keysym(Keysym::bracketright),
        // The separator can't be written on its own
        "PLUS" => keysym(Keysym::plus),
        "MOUSE1" => Ok(Name::Pointer(Keys::Mouse1)),
        "MOUSE2" => Ok(Name::Pointer(Keys::Mouse2)),
        "MOUSE3" => Ok(Name::Pointer(Keys::Mouse3)),
        "MOUSE4" => Ok(Name::Pointer(Keys::Mouse4)),
        "MOUSE5" => Ok(Name::Pointer(Keys::Mouse5)),
        "MOUSE6" => Ok(Name::Pointer(Keys::Mouse6)),
        "MOUSE7" => Ok(Name::Pointer(Keys::Mouse7)),
        "MOUSE8" => Ok(Name::Pointer(Keys::Mouse8)),
        "MOUSE9" => Ok(Name::Pointer(Keys::Mouse9)),
        "MOUSE10" => Ok(Name::Pointer(Keys::Mouse10)),
        "SCROLLUP" => Ok(Name::Pointer(Keys::ScrollUp)),
        "SCROLLDOWN" => Ok(Name::Pointer(Keys::ScrollDown)),
        "SCROLLLEFT" => Ok(Name::Pointer(Keys::ScrollLeft)),
        "SCROLLRIGHT" => Ok(Name::Pointer(Keys::ScrollRight)),
        _ => {
            // A single character, by the key labelled with it: letters in
            // either case mean the same key.
            let mut chars = token.chars();
            if let (Some(ch), None) = (chars.next(), chars.next()) {
                let lower = ch.to_lowercase().next().unwrap_or(ch);
                return keysym(xkb::utf32_to_keysym(lower as u32));
            }
            // Any other xkb keysym name, e.g. F13 or XF86AudioMute
            match xkb::keysym_from_name(token, xkb::KEYSYM_CASE_INSENSITIVE) {
                sym if sym.raw() != 0 => keysym(sym),
                _ if token.is_empty() => Err("empty key name (use PLUS for the + key)".to_string()),
                _ => Err(format!("unknown key name {:?}", token)),
            }
        }
    }
}

/// The keys that act as a modifier, or the usual ones if the layout has none.
fn modifier_keys(layout: &Layout, modifier: Modifier) -> Vec<u32> {
    let keys = layout.keys_for(modifier);
    if !keys.is_empty() {
        return keys;
    }
    let usual = match modifier {
        Modifier::Alt => vec![Keys::LeftAlt, Keys::RightAlt],
        Modifier::Ctrl => vec![Keys::LeftCtrl, Keys::RightCtrl],
        Modifier::Shift => vec![Keys::LeftShift, Keys::RightShift],
        Modifier::Super => vec![Keys::LeftMod, Keys::RightMod],
        Modifier::AltGr => vec![Keys::RightAlt],
    };
    usual.into_iter().map(|key| key as u32).collect()
}

fn sorted(mut keys: Vec<u32>) -> Vec<u32> {
    keys.sort_unstable();
    keys.dedup();
    keys
}

/// Whether a key press sets a binding off, and how directly: 0 when the key
/// typed the binding's character (or the binding is modifiers or a mouse
/// button), 1 when only its unmodified character matched, as for SHIFT+A, and
/// 2 when it's where a later layout types the character. None if it doesn't
/// match.
pub fn match_rank(parsed: &Parsed, observed: &Observed) -> Option<u8> {
    let combo = observed.combo.as_ref()?;
    let (pressed, held) = combo.split_last()?;
    match &parsed.target {
        Target::Modifiers => assign(&parsed.held, combo, &[]).then_some(0),
        Target::Pointer(key) => (pressed == key && assign(&parsed.held, held, &[])).then_some(0),
        Target::Typed { keysym, elsewhere } => {
            let typed = observed.typed.as_ref()?;
            // Held keys that act as one of these modifiers may be held without
            // being in the binding.
            let acting_as = |modifiers: &[Modifier]| -> Vec<u32> {
                held.iter()
                    .zip(&observed.held_modifiers)
                    .filter(|(_, modifier)| modifier.is_some_and(|modifier| modifiers.contains(&modifier)))
                    .map(|(key, _)| *key)
                    .collect()
            };
            if typed.keysym == *keysym && assign(&parsed.held, held, &acting_as(&typed.consumed)) {
                return Some(0);
            }
            if typed.base == *keysym && assign(&parsed.held, held, &[]) {
                return Some(1);
            }
            let found = elsewhere.as_ref()?;
            let needed_held = found
                .modifiers
                .iter()
                .all(|modifier| observed.held_modifiers.contains(&Some(*modifier)));
            (found.keys.contains(pressed) && needed_held && assign(&parsed.held, held, &acting_as(&found.modifiers)))
                .then_some(2)
        }
    }
}

/// Whether each part can have its own key from `keys`, in any order, with
/// any keys left over in `optional`.
fn assign(parts: &[Vec<u32>], keys: &[u32], optional: &[u32]) -> bool {
    fn go(parts: &[Vec<u32>], keys: &mut Vec<u32>, optional: &[u32]) -> bool {
        let Some((part, rest)) = parts.split_first() else {
            return keys.iter().all(|key| optional.contains(key));
        };
        for i in 0..keys.len() {
            if part.contains(&keys[i]) {
                let key = keys.remove(i);
                if go(rest, keys, optional) {
                    return true;
                }
                keys.insert(i, key);
            }
        }
        false
    }
    go(parts, &mut keys.to_vec(), optional)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracker::Tracker;
    use input::event::keyboard::KeyState;

    fn layout(names: &str) -> Layout {
        Layout::from_names(names, "", "", "test").unwrap()
    }

    fn parse(binding: &str, layout: &Layout) -> Parsed {
        parse_binding(binding, layout).unwrap()
    }

    fn typed(ch: char) -> Target {
        Target::Typed { keysym: xkb::utf32_to_keysym(ch as u32), elsewhere: None }
    }

    /// Presses keys in order on a fresh keyboard and says whether the last
    /// press sets the binding off.
    fn fires(binding: &str, layout: &Layout, keys: &[Keys]) -> bool {
        let parsed = parse(binding, layout);
        let mut tracker = Tracker::new(layout);
        let mut last = None;
        for key in keys {
            last = Some(tracker.key(*key as u32, KeyState::Pressed));
        }
        match_rank(&parsed, &last.unwrap()).is_some()
    }

    #[test]
    fn named_keys_are_what_they_type() {
        let us = layout("us");
        let test_cases = [
            ("Space", Keysym::space),
            ("Enter", Keysym::Return),
            ("Backspace", Keysym::BackSpace),
            ("Tab", Keysym::Tab),
            ("Escape", Keysym::Escape),
            ("Up", Keysym::Up),
            ("PageDown", Keysym::Next),
            ("Comma", Keysym::comma),
            ("Dash", Keysym::minus),
            ("Quote", Keysym::apostrophe),
            ("BackTick", Keysym::grave),
            ("LeftSquare", Keysym::bracketleft),
            ("Plus", Keysym::plus),
            ("A", Keysym::a),
            ("a", Keysym::a),
            ("1", Keysym::_1),
            ("F12", Keysym::F12),
            ("XF86AudioMute", Keysym::XF86_AudioMute),
        ];
        for (input, keysym) in test_cases {
            let expected = Parsed { held: vec![], target: Target::Typed { keysym, elsewhere: None } };
            assert_eq!(parse(input, &us), expected, "Failed for input: {}", input);
        }
        assert_eq!(parse("Mouse4", &us).target, Target::Pointer(Keys::Mouse4 as u32));
        assert_eq!(parse("ScrollUp", &us).target, Target::Pointer(Keys::ScrollUp as u32));
    }

    #[test]
    fn modifiers_are_held_keys() {
        let us = layout("us");
        assert_eq!(parse("ALT+T", &us), Parsed { held: vec![vec![56, 100]], target: typed('t') });
        assert_eq!(parse("LEFTALT+T", &us).held, vec![vec![56]]);
        assert_eq!(parse("RIGHTMOD+T", &us).held, vec![vec![126]]);
        assert_eq!(parse("SPACE+T", &us).held, vec![vec![57]]);
        assert_eq!(parse("SHIFT+ALT", &us), Parsed { held: vec![vec![42, 54], vec![56, 100]], target: Target::Modifiers });
    }

    #[test]
    fn characters_match_what_is_typed() {
        let us = layout("us");
        use Keys::*;
        // > is Shift+. on US, and the Shift is part of typing it
        assert!(fires("MOD+>", &us, &[LeftMod, LeftShift, Period]));
        assert!(fires("MOD+>", &us, &[RightShift, LeftMod, Period]));
        assert!(!fires("MOD+>", &us, &[LeftMod, Period]));
        assert!(fires("MOD+&", &us, &[LeftMod, LeftShift, Num7]));
        assert!(!fires("MOD+&", &us, &[LeftMod, Num7]));
        // Writing the Shift as well is fine
        assert!(fires("MOD+SHIFT+&", &us, &[LeftMod, LeftShift, Num7]));
        // Other modifiers still have to be in the binding
        assert!(!fires("MOD+>", &us, &[LeftMod, LeftCtrl, LeftShift, Period]));
    }

    #[test]
    fn characters_follow_the_layout() {
        use Keys::*;
        let se = layout("se");
        // > is Shift and the <> key next to left Shift; Shift+. types :
        assert!(fires("MOD+>", &se, &[LeftMod, LeftShift, Keys::LessGreater]));
        assert!(!fires("MOD+>", &se, &[LeftMod, LeftShift, Period]));
        assert!(fires("MOD+:", &se, &[LeftMod, LeftShift, Period]));

        let fr = layout("fr");
        assert!(fires("MOD+&", &fr, &[LeftMod, Num1]));
        assert!(fires("MOD+_", &fr, &[LeftMod, Num8]));
        assert!(fires("ALT+A", &fr, &[LeftAlt, Q]));
        assert!(!fires("ALT+A", &fr, &[LeftAlt, A]));
        assert!(fires("MOD+8", &fr, &[LeftMod, LeftShift, Num8]));
        assert!(fires("MOD+@", &fr, &[LeftMod, RightAlt, Num0])); // AltGr+0
    }

    #[test]
    fn modified_letters_and_keys_still_match() {
        use Keys::*;
        let us = layout("us");
        assert!(fires("SHIFT+A", &us, &[LeftShift, A]));
        assert!(!fires("A", &us, &[LeftShift, A]), "Shift wasn't in the binding");
        assert!(fires("MOD+SHIFT+DASH", &us, &[RightMod, RightShift, Dash]));
        assert!(fires("MOD+SHIFT+7", &us, &[LeftMod, LeftShift, Num7]));
        assert!(fires("CTRL+ALT+T", &us, &[LeftAlt, LeftCtrl, T]));
    }

    #[test]
    fn characters_only_a_later_layout_has_use_its_key() {
        use Keys::*;
        let us_se = layout("us,se");
        // The first layout is active, where that key types [
        assert!(fires("MOD+å", &us_se, &[LeftMod, LeftSquare]));
        assert!(!fires("MOD+å", &us_se, &[LeftMod, RightSquare]));
    }

    #[test]
    fn bad_bindings_are_an_error() {
        let us = layout("us");
        assert_eq!(parse_binding("ALT+NOPE", &us), Err("unknown key name \"NOPE\"".to_string()));
        assert!(parse_binding("MOD+ж", &us).unwrap_err().starts_with("no key types ж in your keyboard layout"));
        assert!(parse_binding("MOD++", &us).unwrap_err().contains("use PLUS"));
        assert!(parse_binding("A+B", &us).unwrap_err().contains("only have one key besides modifiers"));
    }

    #[test]
    fn generic_modifiers_match_either_side() {
        use Keys::*;
        let us = layout("us");
        for (binding, left, right) in [
            ("ALT+T", LeftAlt, RightAlt),
            ("CTRL+T", LeftCtrl, RightCtrl),
            ("SHIFT+T", LeftShift, RightShift),
            ("MOD+T", LeftMod, RightMod),
        ] {
            assert!(fires(binding, &us, &[left, T]), "left side failed for {}", binding);
            assert!(fires(binding, &us, &[right, T]), "right side failed for {}", binding);
        }
    }

    #[test]
    fn sided_modifiers_match_one_side() {
        use Keys::*;
        let us = layout("us");
        for (binding, side, other) in [
            ("LEFTALT+T", LeftAlt, RightAlt),
            ("RIGHTALT+T", RightAlt, LeftAlt),
            ("LEFTCTRL+T", LeftCtrl, RightCtrl),
            ("RIGHTCTRL+T", RightCtrl, LeftCtrl),
            ("LEFTSHIFT+T", LeftShift, RightShift),
            ("RIGHTSHIFT+T", RightShift, LeftShift),
            ("LEFTMOD+T", LeftMod, RightMod),
            ("RIGHTMOD+T", RightMod, LeftMod),
        ] {
            assert!(fires(binding, &us, &[side, T]), "{} should match its own side", binding);
            assert!(!fires(binding, &us, &[other, T]), "{} should not match the other side", binding);
        }
    }

    #[test]
    fn modifier_only_bindings_match_in_any_order() {
        use Keys::*;
        let us = layout("us");
        assert!(fires("SHIFT+ALT", &us, &[LeftShift, LeftAlt]));
        assert!(fires("SHIFT+ALT", &us, &[LeftAlt, LeftShift]));
        assert!(fires("MOD", &us, &[LeftMod]));
        assert!(!fires("MOD", &us, &[LeftAlt, LeftMod]));
    }

    #[test]
    fn assign_needs_a_key_per_part() {
        assert!(assign(&[vec![1, 2], vec![3]], &[3, 2], &[]));
        assert!(!assign(&[vec![1, 2], vec![3]], &[3], &[]), "missing a part");
        assert!(!assign(&[vec![1, 2]], &[1, 2], &[]), "extra key");
        assert!(assign(&[vec![1, 2]], &[1, 2], &[2]), "extra key that's optional");
    }
}
