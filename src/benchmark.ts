import type { Board } from './board';
import type { Board as WasmBoard } from '../wasm/pkg/wasm.js';

export function benchmark(board: Board, iterations: number) {
  return measure(board, iterations, (count) => {
    for (let i = 0; i < count; i++) {
      board.update();
    }
  });
}

export function benchmarkWasmBatch(board: WasmBoard, iterations: number) {
  return measure(board, iterations, (count) => board.update_many(count));
}

function measure(board: Board, iterations: number, runUpdates: (count: number) => void) {
  if (!Number.isInteger(iterations) || iterations <= 0 || iterations > 0xffffffff) {
    throw new RangeError('iterations must be an integer between 1 and u32::MAX');
  }

  runUpdates(100);

  const start = performance.now();

  runUpdates(iterations);

  const elapsed = performance.now() - start;

  return {
    width: board.width(),
    height: board.height(),
    iterations,
    totalMs: elapsed,
    msPerUpdate: elapsed / iterations,
  };
}
