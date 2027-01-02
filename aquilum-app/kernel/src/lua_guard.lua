-- Replacements for the base functions that let a pack outlive its time limit.
-- The limit is an error raised from a debug hook, so anything that catches
-- errors has to raise it again once the time is over, and no pack code may run
-- while Lua keeps hooks disabled.
local expired = ...
local pcall, error, type, rawget = pcall, error, type, rawget
local setmetatable, select = setmetatable, select
local create, resume, close = coroutine.create, coroutine.resume, coroutine.close
local LIMIT = "Lua execution budget exceeded"

local function checked(...)
  if expired() then error(LIMIT, 0) end
  return ...
end

function _G.pcall(...)
  return checked(pcall(...))
end

-- The handler runs after the failed call returned. Lua itself would run it
-- inside the hook that raised the error, where the hook cannot fire again.
local function handled(handler, ok, ...)
  checked()
  if ok then return true, ... end
  return false, select(2, checked(pcall(handler, ...)))
end

function _G.xpcall(call, handler, ...)
  return handled(handler, pcall(call, ...))
end

function coroutine.resume(...)
  return checked(resume(...))
end

-- Closing a coroutine that was stopped by the hook runs its `__close` methods
-- with hooks still disabled.
function coroutine.close(...)
  checked()
  return checked(close(...))
end

local function unwrapped(ok, ...)
  checked()
  if ok then return ... end
  error((...), 0)
end

function coroutine.wrap(call)
  local thread = create(call)
  return function(...) return unwrapped(resume(thread, ...)) end
end

-- Finalizers also run with hooks disabled.
function _G.setmetatable(object, meta)
  if type(meta) == "table" and rawget(meta, "__gc") ~= nil then
    error("__gc is not available to plugins", 2)
  end
  return setmetatable(object, meta)
end
