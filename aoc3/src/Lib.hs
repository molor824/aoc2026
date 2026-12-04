module Lib
  ( countSquares,
    countRotatedSquares,
  )
where

import qualified Data.Vector as V

countSquares :: String -> Int
countSquares src =
  let cols = treeCols 0 src
      m = treeMap src
      rows = V.length m `div` cols
      trs = trees (0, 0) src
   in foldl (\c o -> scanSquares o 1 (cols, rows) m c) 0 trs

countRotatedSquares :: String -> Int
countRotatedSquares src =
  let cols = treeCols 0 src
      m = treeMap src
      rows = V.length m `div` cols
      trs = trees (0, 0) src
   in foldl (\c o -> scanRotatedSquares o 1 0 (cols, rows) m c) 0 trs

scanSquares :: (Int, Int) -> Int -> (Int, Int) -> V.Vector Bool -> Int -> Int
scanSquares (x, y) len (cols, rows) m count
  | len + x >= cols || len + y >= rows = count
  | otherwise =
      scanSquares
        (x, y)
        (len + 1)
        (cols, rows)
        m
        (if isSquare cols (x, y) len m then count + 1 else count)

scanRotatedSquares :: (Int, Int) -> Int -> Int -> (Int, Int) -> V.Vector Bool -> Int -> Int
scanRotatedSquares (x, y) len rotate (cols, rows) m count
  | len >= cols || len >= rows = count
  | otherwise =
      scanRotatedSquares
        (x, y)
        (if rotate >= len then len + 1 else len)
        (if rotate >= len then 0 else rotate + 1)
        (cols, rows)
        m
        (if isRotatedSquare cols (x, y) len rotate m then count + 1 else count)

isRotatedSquare :: Int -> (Int, Int) -> Int -> Int -> V.Vector Bool -> Bool
isRotatedSquare cols (x, y) len rotate m =
  len > 0
    && rotate < len
    && isTree cols (x + len - rotate, y + rotate) m
    && isTree cols (x - rotate, y + len - rotate) m
    && isTree cols (x + len - rotate * 2, y + len) m

isSquare :: Int -> (Int, Int) -> Int -> V.Vector Bool -> Bool
isSquare cols (x, y) len m =
  len > 0 && isTree cols (x + len, y) m && isTree cols (x, y + len) m && isTree cols (x + len, y + len) m

isTree :: Int -> (Int, Int) -> V.Vector Bool -> Bool
isTree cols (x, y) treemap =
  if x < 0 || x >= cols || y < 0
    then False
    else case treemap V.!? (x + y * cols) of
      Just b -> b
      Nothing -> False

treeMap :: String -> V.Vector Bool
treeMap str = V.fromList $ (== '#') <$> filter (\ch -> ch == '.' || ch == '#') str

treeCols :: Int -> String -> Int
treeCols cols "" = cols
treeCols cols (ch : rest)
  | ch == '\n' = cols
  | ch == '.' || ch == '#' = treeCols (cols + 1) rest
  | otherwise = treeCols cols rest

trees :: (Int, Int) -> String -> [(Int, Int)]
trees _ "" = []
trees (x, y) (ch : rest) = case ch of
  '\n' -> trees (0, y + 1) rest
  '.' -> trees (x + 1, y) rest
  '#' -> trees (x + 1, y) rest ++ [(x, y)]
  _ -> trees (x, y) rest
