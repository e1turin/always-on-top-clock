<<<<<<< HEAD
use gpui::{rgb, Action, FontFeatures, Hsla, KeyBinding, Window};
=======
use chrono::{Local, Timelike};
use gpui::{rgb, Context, FontFeatures, Hsla, Task, Window};
>>>>>>> 9587f4d (fix time freeze on system sleep)
use std::sync::Arc;
use std::time::Duration;

/// Keep waits short even for minute displays: monotonic timers can pause during sleep.
pub fn clock_ticks<T: 'static>(cx: &mut Context<T>, show_seconds: bool) -> Task<()> {
    let executor = cx.background_executor().clone();
    cx.spawn(async move |view, cx| {
        let mut previous = None;
        loop {
            let now = Local::now();
            let key = (now.hour(), now.minute(), show_seconds.then(|| now.second()));
            if previous != Some(key) {
                if view.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
                previous = Some(key);
            }
            let delay = 1_000_000_000 - now.nanosecond() % 1_000_000_000;
            executor.timer(Duration::from_nanos(delay.into())).await;
        }
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Dark,
    Light,
}

/// Creates the common new, close, and quit bindings for this platform.
pub fn window_shortcuts(
    new_window: impl Action,
    close_window: impl Action,
    quit: impl Action,
) -> [KeyBinding; 3] {
    // GPUI's static key bindings do not resolve the `secondary-` alias.
    let (new_key, close_key, quit_key) = if cfg!(target_os = "macos") {
        ("cmd-n", "cmd-w", "cmd-q")
    } else {
        ("ctrl-n", "ctrl-w", "ctrl-q")
    };
    [
        KeyBinding::new(new_key, new_window, None),
        KeyBinding::new(close_key, close_window, None),
        KeyBinding::new(quit_key, quit, None),
    ]
}

/// Hands window movement over to the compositor / window manager. On Linux,
/// `WindowControlArea::Drag` is ignored, so dragging must be started manually;
/// Windows and macOS already handle it via the control area.
pub fn start_window_drag(_window: &Window) {
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    _window.start_window_move();
}

/// Enables the OpenType `tnum` (tabular figures) feature, making all digits
/// equally wide so clock numbers don't shift when digits change.
pub fn tabular_figures() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

impl Default for Theme {
    fn default() -> Self {
        #[cfg(feature = "light-theme")]
        {
            Theme::Light
        }

        #[cfg(not(feature = "light-theme"))]
        {
            Theme::Dark
        }
    }
}

impl Theme {
    pub fn toggle(&mut self) {
        *self = match self {
            Theme::Dark => Theme::Light,
            Theme::Light => Theme::Dark,
        };
    }

    pub fn bg(self) -> Hsla {
        match self {
            Theme::Dark => rgb(0x000000).into(),
            Theme::Light => rgb(0xffffff).into(),
        }
    }

    pub fn fg(self) -> Hsla {
        match self {
            Theme::Dark => rgb(0xffffff).into(),
            Theme::Light => rgb(0x000000).into(),
        }
    }

    pub fn muted(self) -> Hsla {
        match self {
            Theme::Dark => rgb(0x666666).into(),
            Theme::Light => rgb(0x999999).into(),
        }
    }

    pub fn dim(self) -> Hsla {
        match self {
            Theme::Dark => rgb(0x222222).into(),
            Theme::Light => rgb(0xdddddd).into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::window_shortcuts;
    use gpui::{actions, AsKeystroke, Modifiers};

    actions!(shortcut_tests, [TestAction]);

    #[test]
    fn window_shortcuts_use_the_platform_modifier() {
        let bindings = window_shortcuts(TestAction, TestAction, TestAction);
        let is_mac = cfg!(target_os = "macos");
        let expected = Modifiers {
            platform: is_mac,
            control: !is_mac,
            ..Default::default()
        };
        for (binding, key) in bindings.iter().zip(["n", "w", "q"]) {
            assert_eq!(binding.keystrokes().len(), 1);
            let keystroke = binding.keystrokes()[0].as_keystroke();
            assert_eq!(keystroke.key, key);
            assert_eq!(keystroke.modifiers, expected);
        }
    }
}
