-- Swedish config for the end-to-end test (testing/vm/e2e.sh): characters
-- are matched by what the pressed key types.
keyboard{ layout = "se" }

local function mark(name)
	return "touch /tmp/wbindkeys-e2e/" .. name
end

bind("MOD+>", mark("mod-greater")) -- Shift and the <> key
bind("MOD+:", mark("mod-colon")) -- Shift and the . key
bind("MOD+|", mark("mod-bar")) -- AltGr and the <> key
