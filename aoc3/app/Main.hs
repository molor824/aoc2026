module Main (main) where

import Lib

main :: IO ()
main = do
  input1 <- readFile "input1"
  input2 <- readFile "input2"
  print $ countSquares input1
  print $ countRotatedSquares input2
