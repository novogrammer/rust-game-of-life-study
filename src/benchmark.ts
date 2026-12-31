import type { Board } from './board';

export function benchmark(board: Board, iterations: number) {
  if (!Number.isInteger(iterations) || iterations <= 0) {
    throw new RangeError('iterations must be a positive integer');
  }

  for (let i = 0; i < 100; i++) {
    board.update();
  }

  const start = performance.now();

  for (let i = 0; i < iterations; i++) {
    board.update();
  }

  const elapsed = performance.now() - start;

  return {
    width: board.width(),
    height: board.height(),
    iterations,
    totalMs: elapsed,
    msPerUpdate: elapsed / iterations,
  };
}
