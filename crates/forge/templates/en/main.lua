-- UE4SS runs this file once, when it starts the mod.
-- "print" does not end the line by itself: finish each message with "\n".
print("[{id}] Started\n")

-- Example: pressing F7 writes a message in the UE4SS console.
RegisterKeyBind(Key.F7, function()
    -- Anything that touches objects of the game has to go in here.
    ExecuteInGameThread(function()
        print("[{id}] You pressed F7\n")
    end)
end)
