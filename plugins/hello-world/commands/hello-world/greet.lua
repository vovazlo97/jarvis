-- hello-world plugin
-- Demonstrates: slot extraction, system notify, audio feedback
--
-- Voice trigger examples:
--   EN: "hello Alice"  → slot name = "Alice"
--   RU: "привет Алиса" → slot name = "Алиса"

local lang = jarvis.context.language
local name = jarvis.context.slots.name or "World"

local greeting
if lang == "ru" then
    greeting = "Привет, " .. name .. "!"
else
    greeting = "Hello, " .. name .. "!"
end

jarvis.log("info", "hello-world: " .. greeting)
jarvis.system.notify("Jarvis", greeting)
jarvis.audio.play_ok()

return { chain = false }
