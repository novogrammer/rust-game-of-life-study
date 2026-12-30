import './style.scss'

import init, { Board } from '../wasm/pkg/wasm.js';

await init();

const board = new Board(8, 8);

function logValues(board: Board) {
  const width = board.width();
  const height = board.height();

  console.log(
    Array.from({ length: height }, (_, y) =>
      Array.from({ length: width }, (_, x) => board.get(x, y)).join(",")
    ).join("\n")
  );
}
function setupGlider(board:Board){
  board.set(1,0,1);
  board.set(2,1,1);
  board.set(0,2,1);
  board.set(1,2,1);
  board.set(2,2,1);
}

function benchmark(board: Board, iterations: number) {
  for (let i = 0; i < 100; i++) {
    board.update();
  }

  const start = performance.now();

  for (let i = 0; i < iterations; i++) {
    board.update();
  }

  const elapsed = performance.now() - start;

  console.log({
    width: board.width(),
    height: board.height(),
    iterations,
    totalMs: elapsed,
    msPerUpdate: elapsed / iterations,
  });
}

logValues(board);
setupGlider(board);
logValues(board);
board.update();
logValues(board);
board.update();
logValues(board);

const benchmarkBoard = new Board(board.width(), board.height());
try {
  setupGlider(benchmarkBoard);
  benchmark(benchmarkBoard, 1000);
} finally {
  benchmarkBoard.free();
}

