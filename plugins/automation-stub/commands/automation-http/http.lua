-- automation-stub: HTTP pattern example
-- Demonstrates: jarvis.http.json(), error handling, response parsing
--
-- Uses worldtimeapi.org — returns current UTC time from the internet.
-- Replace the URL with any JSON API for your own automation.

local lang = jarvis.context.language

jarvis.log("info", "automation-http: fetching time from worldtimeapi.org")

local resp = jarvis.http.json("http://worldtimeapi.org/api/timezone/Etc/UTC")

local msg
if resp and resp.datetime then
    -- resp.datetime looks like "2024-03-15T12:34:56.789+00:00"
    local date = string.sub(resp.datetime, 1, 10)
    local time = string.sub(resp.datetime, 12, 19)
    if lang == "ru" then
        msg = "Время UTC: " .. time .. ", дата: " .. date
    else
        msg = "UTC time: " .. time .. ", date: " .. date
    end
else
    if lang == "ru" then
        msg = "Не удалось получить время. Проверьте подключение к интернету."
    else
        msg = "Could not fetch time. Check your internet connection."
    end
end

jarvis.log("info", "automation-http: " .. msg)
jarvis.system.notify("Jarvis", msg)
jarvis.audio.play_ok()

return { chain = false }
