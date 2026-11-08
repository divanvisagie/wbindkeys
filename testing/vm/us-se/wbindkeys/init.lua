-- US and Swedish config for the end-to-end test (testing/vm/e2e.sh). US is
-- the first layout, so å, which only Swedish has, is the key that types it
-- there.
keyboard{ layout = "us,se" }

local function mark(name)
	return "touch /tmp/wbindkeys-e2e/" .. name
end

bind("MOD+å", mark("mod-aring"))
bind("MOD+>", mark("mod-greater"))
