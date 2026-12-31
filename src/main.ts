import './style.scss'

import init, { Board as WasmBoard } from '../wasm/pkg/wasm.js';
import type { Board } from './board';
import { benchmark, benchmarkWasmBatch } from './benchmark';
import { JsBoard } from './js-board';

await init();

const board = new WasmBoard(8, 8);

function logValues(board: Board) {
  const width = board.width();
  const height = board.height();

  console.log(
    Array.from({ length: height }, (_, y) =>
      Array.from({ length: width }, (_, x) => board.get(x, y)).join(",")
    ).join("\n")
  );
}
function setupGlider(board: Board){
  board.set(1,0,1);
  board.set(2,1,1);
  board.set(0,2,1);
  board.set(1,2,1);
  board.set(2,2,1);
}

logValues(board);
setupGlider(board);
logValues(board);
board.update();
logValues(board);
board.update();
logValues(board);

const width = 128;
const height = 128;
const iterations = 100_000;
const wasmBoard = new WasmBoard(width, height);
const wasmBatchBoard = new WasmBoard(width, height);
try {
  const jsBoard = new JsBoard(width, height);
  setupGlider(wasmBoard);
  setupGlider(wasmBatchBoard);
  setupGlider(jsBoard);

  const wasmResult = benchmark(wasmBoard, iterations);
  const wasmBatchResult = benchmarkWasmBatch(wasmBatchBoard, iterations);
  const jsResult = benchmark(jsBoard, iterations);

  const wasmValues = wasmBoard.dump();
  for (const values of [wasmBatchBoard.dump(), jsBoard.dump()]) {
    if (
      wasmValues.length !== values.length ||
      !wasmValues.every((value, index) => value === values[index])
    ) {
      throw new Error('Benchmark boards do not match');
    }
  }

  console.table([
    { implementation: 'Rust/Wasm (JS loop)', ...wasmResult },
    { implementation: 'Rust/Wasm (Rust loop)', ...wasmBatchResult },
    { implementation: 'JavaScript (JS loop)', ...jsResult },
  ]);
} finally {
  wasmBoard.free();
  wasmBatchBoard.free();
}

