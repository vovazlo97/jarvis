-- automation-stub: process spawn pattern example
-- Demonstrates: jarvis.system.exec(), stdout capture, error handling
--
-- Runs the system "hostname" command and reads its output.
-- Replace with any shell command for your own automation.
-- NOTE: requires sandbox = "full" in command.toml

local lang = jarvis.context.language

jarvis.log("info", "automation-process: running hostname command")

local result = jarvis.system.exec("hostname")

local msg
if result.success then
    local hostname = string.gsub(result.stdout, "%s+", "")  -- trim whitespace
    if lang == "ru" then
        msg = "Имя компьютера: " .. hostname
    else
        msg = "Computer name: " .. hostname
    end
else
    if lang == "ru" then
        msg = "Команда завершилась с ошибкой: " .. result.stderr
    else
        msg = "Command failed: " .. result.stderr
    end
end

jarvis.log("info", "automation-process: " .. msg)
jarvis.system.notify("Jarvis", msg)
jarvis.audio.play_ok()

return { chain = false }
