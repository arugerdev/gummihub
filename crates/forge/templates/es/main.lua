-- UE4SS ejecuta este archivo una vez, cuando inicia el mod.
-- "print" no salta de línea por sí solo: termina cada mensaje con "\n".
print("[{id}] Iniciado\n")

-- Ejemplo: al pulsar F7 se escribe un mensaje en la consola de UE4SS.
RegisterKeyBind(Key.F7, function()
    -- Todo lo que toque objetos del juego tiene que ir aquí dentro.
    ExecuteInGameThread(function()
        print("[{id}] Has pulsado F7\n")
    end)
end)
