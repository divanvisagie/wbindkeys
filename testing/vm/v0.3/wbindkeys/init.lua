-- Config written for wbindkeys 0.3, before bindings followed the keyboard
-- layout, kept as it was so the end-to-end test (testing/vm/e2e.sh) catches
-- regressions for configs from then. It has no keyboard{} line on purpose.
-- Every binding touches a marker file named after it, which press.py checks
-- after each combo.

local function mark(name)
	return "touch /tmp/wbindkeys-e2e/" .. name
end

-- Physical keys for & and _ on French AZERTY and US QWERTY
bind("MOD+8", mark("mod-8"))
bind("MOD+1", mark("mod-1"))
bind("MOD+SHIFT+7", mark("mod-shift-7"))
bind("MOD+SHIFT+DASH", mark("mod-shift-dash"))

-- ALT matches either side, RIGHTALT only the right
bind("ALT+E", mark("alt-e"))
bind("RIGHTALT+T", mark("rightalt-t"))

-- When both match, the one-sided binding wins
bind("ALT+K", mark("alt-k"))
bind("RIGHTALT+K", mark("rightalt-k"))

-- 0.3 needed modifiers pressed in the order written; now any order matches
bind("CTRL+ALT+T", mark("ctrl-alt-t"))

-- Combos that are only modifiers
bind("RIGHTCTRL", mark("rightctrl"))
bind("SHIFT+ALT", mark("shift-alt"))

-- Release bindings run once the combo's keys are let go. Tapping Super on
-- its own runs MOD, but the Super+key cases above must not.
bind("MOD", mark("mod-tap"), { on = "release" })
bind("ALT+1", mark("alt-1-release"), { on = "release" })
