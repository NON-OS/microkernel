-- NONOS Operating System
-- Copyright (C) 2026 NONOS Contributors
-- SPDX-License-Identifier: AGPL-3.0-or-later
--
-- The cases of haskell-test as runner.c calls them (haskell.h): the count
-- of the cases of Cases.hs, and the run of case I. A case is the main of
-- its test, its output UTF-8 as on a Linux host in a UTF-8 locale, the
-- standard output block buffered and the standard error not, as GHC sets
-- them for a file. It ends with 0 when its main returns or exits with
-- ExitSuccess, with N for ExitFailure N, and with 1 for any other
-- exception, which it prints on the standard error as the program name
-- and the exception, as the top handler of GHC does. Every thread the case
-- started and left is killed after it, as the end of its program would end
-- it, and both handles are flushed before runner.c reads the output.
-- haskell_test_settle runs a major collection after a case and yields
-- to the finalizers it starts, with the output elsewhere (haskell.h).
module HaskellTest () where

import Cases (cases)
import Control.Concurrent (killThread, myThreadId, yield)
import Control.Monad (replicateM_)
import Control.Exception (SomeException, displayException, fromException, try)
import Data.Int (Int32)
import GHC.Conc.Sync (listThreads)
import GHC.IO.Encoding (setLocaleEncoding, utf8)
import System.Exit (ExitCode (..))
import System.IO
import System.Mem (performMajorGC)

foreign export ccall haskell_test_count :: IO Int32
foreign export ccall haskell_test_run :: Int32 -> IO Int32
foreign export ccall haskell_test_settle :: IO ()

haskell_test_count :: IO Int32
haskell_test_count = pure (fromIntegral (length cases))

haskell_test_run :: Int32 -> IO Int32
haskell_test_run i = do
  setLocaleEncoding utf8
  mapM_ (`hSetEncoding` utf8) [stdout, stderr]
  hSetBuffering stdout (BlockBuffering Nothing)
  hSetBuffering stderr NoBuffering
  before <- listThreads
  ended <- try (cases !! fromIntegral i)
  code <- either verdict (const (pure 0)) ended
  me <- myThreadId
  after <- listThreads
  mapM_ killThread [t | t <- after, t `notElem` before, t /= me]
  hFlush stdout
  hFlush stderr
  pure code

haskell_test_settle :: IO ()
haskell_test_settle = do
  performMajorGC
  replicateM_ 16 yield
  hFlush stdout
  hFlush stderr

verdict :: SomeException -> IO Int32
verdict e = case fromException e of
  Just ExitSuccess -> pure 0
  Just (ExitFailure n) -> pure (fromIntegral n)
  Nothing -> do
    hFlush stdout
    hPutStrLn stderr ("haskell-test: " ++ displayException e)
    pure 1
