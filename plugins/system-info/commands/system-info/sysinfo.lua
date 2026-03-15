-- system-info plugin
-- Demonstrates: jarvis.sysinfo.cpu_usage(), jarvis.sysinfo.memory()
--
-- Voice trigger examples:
--   EN: "system info", "cpu usage", "how much ram"
--   RU: "системная информация", "загрузка процессора"

local lang = jarvis.context.language

local cpu = math.floor(jarvis.sysinfo.cpu_usage() + 0.5)
local mem = jarvis.sysinfo.memory()

local msg
if lang == "ru" then
    msg = string.format(
        "Процессор: %d%%. Память: %d из %d МБ (%d%%)",
        cpu, mem.used_mb, mem.total_mb, mem.percent
    )
else
    msg = string.format(
        "CPU: %d%%. RAM: %d of %d MB (%d%% used)",
        cpu, mem.used_mb, mem.total_mb, mem.percent
    )
end

jarvis.log("info", "system-info: " .. msg)
jarvis.system.notify("Jarvis", msg)
jarvis.audio.play_ok()

return { chain = false }
