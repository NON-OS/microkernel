-- NONOS Operating System
-- Copyright (C) 2026 NONOS Contributors
-- SPDX-License-Identifier: AGPL-3.0-or-later
--
-- The program build.sh makes with the cross compiler, once for each
-- runtime: the standard library, a lazy list, an Integer past 64 bits (the
-- native bignum), a thread of the runtime and an MVar, and an exception
-- caught.
import Control.Concurrent (forkIO, newEmptyMVar, putMVar, takeMVar)
import Control.Exception (ArithException, evaluate, try)

main :: IO ()
main = do
  putStrLn "hello from Haskell on NONOS"
  print (sum (takeWhile (< 1000) (filter odd (map (^ 2) [1 :: Int ..]))))
  print (product [1 .. 25 :: Integer])
  box <- newEmptyMVar
  _ <- forkIO (putMVar box (length (show (2 ^ (200 :: Int) :: Integer))))
  takeMVar box >>= print
  r <- try (evaluate (1 `div` (0 :: Int)))
  putStrLn (either (\e -> "caught: " ++ show (e :: ArithException)) show r)
